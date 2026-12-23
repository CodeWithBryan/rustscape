//! BorderGuardDialogue, PrinceAliDialogue, AggieDialogue and
//! LadyKeliDialogue: one open dialogue plugin per [`Talk`].
use super::{
    Arg, BRONZE_KEY, COINS, Dialogue, Error, Expr, Host, KELI_GUARD, PRINCE_ALI_DISGUISED, Pulse,
    PulseKind, Result, Speaker, remove_all,
};

/// BorderGuardDialogue's `LOCATIONS`.
const LOCATIONS: [[i32; 3]; 7] = [
    [3267, 3228, 0],
    [3267, 3229, 0],
    [3268, 3228, 0],
    [3268, 3228, 0],
    [3267, 3227, 0],
    [3268, 3227, 0],
    [3268, 3227, 0],
];
const SOFT_CLAY: i32 = 1761;
const KEY_PRINT: i32 = 2423;
/// PrinceAliDialogue's `DISGUISE`.
const DISGUISE: [(i32, i32); 4] = [(2424, 1), (2419, 1), (BRONZE_KEY, 1), (1013, 1)];
const ASHES: i32 = 592;
const POT_OF_FLOUR: i32 = 1933;
const REDBERRIES: i32 = 1951;
const BUCKET_OF_WATER: i32 = 1929;
const JUG_OF_WATER: i32 = 1937;
/// AggieDialogue's `PASTE_SOLID_INGREDIENTS`.
const PASTE_SOLIDS: [(i32, i32); 3] = [(ASHES, 1), (REDBERRIES, 1), (POT_OF_FLOUR, 1)];
const PASTE: i32 = 2424;
const WOAD_LEAVES: i32 = 1793;
const ONIONS: i32 = 1957;
const BLUE_DYE: i32 = 1767;
const YELLOW_DYE: i32 = 1765;
const RED_DYE: i32 = 1763;
const AGGIE_ANIMATION: i32 = 4352;
const CAULDRON: [i32; 3] = [3085, 3258, 0];
const DYES: [&str; 3] = [
    "What do you need to make a red dye?",
    "What do you need to make yellow dye?",
    "What do you need to make blue dye?",
];

/// One open dialogue plugin: its class, `stage`, `npc` and its own fields.
#[derive(Clone, Debug, PartialEq)]
pub struct Talk<N, O> {
    pub dialogue: Dialogue,
    pub stage: i32,
    pub npc: Option<N>,
    /// BorderGuardDialogue's `door`.
    pub door: Option<O>,
    /// The `quest` field (set by `open`) of PrinceAliDialogue,
    /// LadyKeliDialogue and AggieDialogue.
    pub quest: bool,
}

impl<N: Clone, O: Clone> Talk<N, O> {
    pub fn new(dialogue: Dialogue) -> Self {
        Self {
            dialogue,
            stage: 0,
            npc: None,
            door: None,
            quest: false,
        }
    }

    /// `npc(messages)`: the NPC field speaking (OLD_NORMAL past id 8591,
    /// FRIENDLY otherwise), or the first id without one.
    fn npc<H: Host<N = N, O = O> + ?Sized>(
        &self,
        h: &mut H,
        p: &H::P,
        lines: &[&str],
    ) -> Result<()> {
        let (who, id) = match &self.npc {
            None => (Speaker::Id(self.dialogue.id()), self.dialogue.id()),
            Some(n) => (Speaker::Npc(n.clone()), h.npc_id(n)?),
        };
        let expr = if id > 8591 {
            Expr::OldNormal
        } else {
            Expr::Friendly
        };
        h.send_dialogues(p, who, Some(expr), lines)
    }
    fn player<H: Host<N = N, O = O> + ?Sized>(
        &self,
        h: &mut H,
        p: &H::P,
        lines: &[&str],
    ) -> Result<()> {
        h.send_dialogues(p, Speaker::Player, None, lines)
    }
    fn player_as<H: Host<N = N, O = O> + ?Sized>(
        &self,
        h: &mut H,
        p: &H::P,
        expr: Expr,
        lines: &[&str],
    ) -> Result<()> {
        h.send_dialogues(p, Speaker::Player, Some(expr), lines)
    }
    /// `interpreter.sendDialogues(npc, expression, ...)` with the NPC field
    /// (null: the speaker's read throws).
    fn with_npc<H: Host<N = N, O = O> + ?Sized>(
        &self,
        h: &mut H,
        p: &H::P,
        expr: Option<Expr>,
        lines: &[&str],
    ) -> Result<()> {
        let n = self.npc.clone().ok_or(Error::Null)?;
        h.send_dialogues(p, Speaker::Npc(n), expr, lines)
    }
    fn options<H: Host<N = N, O = O> + ?Sized>(
        &self,
        h: &mut H,
        p: &H::P,
        options: &[&str],
    ) -> Result<()> {
        h.send_options(p, "Select an Option", options)
    }
    fn end<H: Host<N = N, O = O> + ?Sized>(&self, h: &mut H, p: &H::P) -> Result<()> {
        h.close(p)
    }
    /// `npc = (NPC) args[0]`.
    fn take_npc(&mut self, args: &[Arg<N, O>]) -> Result<()> {
        self.npc = match args.first() {
            Some(Arg::Npc(n)) => Some(n.clone()),
            Some(Arg::Null) => None,
            Some(_) => return Err(Error::Cast),
            None => return Err(Error::Index),
        };
        Ok(())
    }
    /// The quest field's `getStage(player)` (a null quest throws).
    fn stage_of<H: Host<N = N, O = O> + ?Sized>(&self, h: &mut H, p: &H::P) -> Result<i32> {
        if !self.quest {
            return Err(Error::Null);
        }
        h.quest_stage(p)
    }

    /// `open(args)`.
    pub fn open<H: Host<N = N, O = O> + ?Sized>(
        &mut self,
        h: &mut H,
        p: &H::P,
        args: &[Arg<N, O>],
    ) -> Result<bool> {
        self.take_npc(args)?;
        match self.dialogue {
            Dialogue::BorderGuard => self.border_open(h, p, args),
            Dialogue::PrinceAli => {
                self.quest = true;
                match h.quest_stage(p)? {
                    50 => {
                        self.player(h, p, &["Prince, I come to rescue you."])?;
                        self.stage = 0;
                    }
                    60 | 100 => {
                        self.with_npc(
                            h,
                            p,
                            None,
                            &[
                                "I owe you my life for that escape. You cannot help me",
                                "this time, they know who you are. Go in peace, friend",
                                "of Al-Kharid",
                            ],
                        )?;
                        self.stage = 100;
                    }
                    _ => self.end(h, p)?,
                }
                Ok(true)
            }
            Dialogue::LadyKeli => {
                self.quest = true;
                match h.quest_stage(p)? {
                    60 | 100 => {
                        let n = self.npc.clone().ok_or(Error::Null)?;
                        h.send_chat(
                            &n,
                            "You tricked me, and tied me up, Guards kill this stranger!",
                        )?;
                        let at = h.location(p)?.ok_or(Error::Null)?;
                        for guard in h.local_npcs(at)? {
                            if h.npc_id(&guard)? == KELI_GUARD {
                                h.send_chat(&guard, "Yes M'lady")?;
                                h.attack(&guard, p)?;
                            }
                        }
                        self.end(h, p)?;
                    }
                    _ => {
                        self.player(
                            h,
                            p,
                            &[
                                "Are you the famous Lady Keli? Leader of the toughest",
                                "gang of mercenary killers around?",
                            ],
                        )?;
                        self.stage = 0;
                    }
                }
                Ok(true)
            }
            Dialogue::Aggie => {
                if args.len() >= 2 {
                    self.options(h, p, &DYES)?;
                    self.stage = 42;
                    return Ok(true);
                }
                self.quest = true;
                self.npc(h, p, &["What can I help you with?"])?;
                self.stage = 0;
                Ok(true)
            }
        }
    }

    /// `handle(interfaceId, buttonId)`.
    pub fn handle<H: Host<N = N, O = O> + ?Sized>(
        &mut self,
        h: &mut H,
        p: &H::P,
        button: i32,
    ) -> Result<bool> {
        match self.dialogue {
            Dialogue::BorderGuard => self.border_handle(h, p, button)?,
            Dialogue::PrinceAli => self.ali_handle(h, p)?,
            Dialogue::LadyKeli => self.keli_handle(h, p, button)?,
            Dialogue::Aggie => self.aggie_handle(h, p, button)?,
        }
        Ok(true)
    }

    fn border_open<H: Host<N = N, O = O> + ?Sized>(
        &mut self,
        h: &mut H,
        p: &H::P,
        args: &[Arg<N, O>],
    ) -> Result<bool> {
        if args.len() == 2 {
            self.door = match &args[1] {
                Arg::Scenery(o) => Some(o.clone()),
                Arg::Null => None,
                _ => return Err(Error::Cast),
            };
        }
        // Each comparison reads `player.getLocation()` again.
        let at = |h: &mut H, i: usize| -> Result<bool> {
            Ok(h.location(p)?.ok_or(Error::Null)? == LOCATIONS[i])
        };
        if at(h, 0)? || at(h, 1)? || at(h, 2)? {
            self.door = h.get_object(LOCATIONS[3])?;
        }
        if at(h, 4)? || at(h, 5)? {
            self.door = h.get_object(LOCATIONS[6])?;
        }
        if self.door.is_none() {
            self.end(h, p)?;
            return Ok(true);
        }
        self.player(h, p, &["Can I come through this gate?"])?;
        self.stage = 0;
        Ok(true)
    }

    fn walk_through<H: Host<N = N, O = O> + ?Sized>(&self, h: &mut H, p: &H::P) -> Result<()> {
        let door = self.door.clone().ok_or(Error::Null)?;
        h.autowalk_door(p, &door)
    }

    fn border_handle<H: Host<N = N, O = O> + ?Sized>(
        &mut self,
        h: &mut H,
        p: &H::P,
        button: i32,
    ) -> Result<()> {
        const WALK: &str = "As you wish. Don't go too near the scorpions.";
        const NEED: &str = "You need 10 gold coins to pay the toll.";
        match self.stage {
            0 => {
                if h.quest_stage(p)? > 50 {
                    self.npc(
                        h,
                        p,
                        &["You may pass for free, you are a friend of Al-Kharid."],
                    )?;
                    self.stage = 100;
                } else {
                    self.npc(h, p, &["You must pay a toll of 10 gold coins to pass."])?;
                    self.stage = 1;
                }
            }
            1 => {
                self.options(
                    h,
                    p,
                    &[
                        "Okay, I'll pay.",
                        "Who does my money go to?",
                        "No thanks, I'll walk around.",
                    ],
                )?;
                self.stage = 2;
            }
            2 => match button {
                1 => {
                    self.end(h, p)?;
                    if !h.contains_item(p, COINS, 10)? {
                        self.end(h, p)?;
                        return Ok(());
                    }
                    if h.remove(p, COINS, 10, true)? {
                        self.walk_through(h, p)?;
                    } else {
                        h.dispatch_message(p, NEED)?;
                    }
                }
                2 => {
                    self.player(h, p, &["Who does my money go to?"])?;
                    self.stage = 20;
                }
                3 => {
                    self.npc(h, p, &[WALK])?;
                    self.stage = 23;
                }
                _ => {}
            },
            20 => {
                self.npc(
                    h,
                    p,
                    &[
                        "The money goes to the city of Al-Kharid.",
                        "Will you pay the toll?",
                    ],
                )?;
                self.stage = 21;
            }
            21 => {
                self.options(h, p, &["Okay, I'll pay.", "No thanks, I'll walk around."])?;
                self.stage = 22;
            }
            22 => match button {
                1 => {
                    self.end(h, p)?;
                    if h.remove(p, COINS, 10, true)? {
                        self.walk_through(h, p)?;
                    } else {
                        h.dispatch_message(p, NEED)?;
                    }
                }
                2 => {
                    self.npc(h, p, &[WALK])?;
                    self.stage = 23;
                }
                _ => {}
            },
            23 => self.end(h, p)?,
            100 => {
                self.end(h, p)?;
                self.walk_through(h, p)?;
            }
            _ => {}
        }
        Ok(())
    }

    fn ali_handle<H: Host<N = N, O = O> + ?Sized>(&mut self, h: &mut H, p: &H::P) -> Result<()> {
        match self.stage {
            100 => self.end(h, p)?,
            0 => {
                self.with_npc(h, p, None, &["That is very kind of you, how do I get out?"])?;
                self.stage = 1;
            }
            1 => {
                self.player(
                    h,
                    p,
                    &[
                        "With a disguise. I have removed the Lady Keli. She is",
                        "tied up, but will not stay tied up for long.",
                    ],
                )?;
                self.stage = 2;
            }
            2 => {
                self.player(h, p, &["Take this disguise, and this key."])?;
                self.stage = 3;
            }
            3 => {
                for (id, amount) in DISGUISE {
                    if !h.contains_item(p, id, amount)? {
                        h.dispatch_message(p, "You don't have all the parts of the disguise.")?;
                        self.end(h, p)?;
                        return Ok(());
                    }
                }
                if remove_all(h, p, &DISGUISE)? {
                    h.send_dialogue(p, &["You hand the disguise and the key to the prince."])?;
                    self.stage = 4;
                    if !self.quest {
                        return Err(Error::Null);
                    }
                    h.set_quest_stage(p, 60)?;
                    h.remove_attribute(p, super::GUARD_DRUNK)?;
                    h.game_attributes_remove(p, super::GUARD_DRUNK)?;
                }
            }
            4 => {
                let n = self.npc.clone().ok_or(Error::Null)?;
                h.transform(&n, PRINCE_ALI_DISGUISED)?;
                h.submit(Pulse::new(50, PulseKind::Restore(n)))?;
                self.with_npc(
                    h,
                    p,
                    None,
                    &[
                        "Thank you my friend, I must leave you now. My",
                        "father will pay you well for this.",
                    ],
                )?;
                self.stage = 5;
            }
            5 => {
                self.player(h, p, &["Go to Leela, she is close to here."])?;
                self.stage = 6;
            }
            6 => {
                let n = self.npc.clone().ok_or(Error::Null)?;
                h.set_invisible(&n, true)?;
                h.submit(Pulse::new(20, PulseKind::Reappear(n)))?;
                h.send_dialogue(
                    p,
                    &[
                        "The prince has escaped, well done! You are now a friend of Al-",
                        "Kharid and may pass through the Al-Kharid toll gate for free.",
                    ],
                )?;
                self.stage = 7;
            }
            7 => self.end(h, p)?,
            _ => {}
        }
        Ok(())
    }

    fn keli_handle<H: Host<N = N, O = O> + ?Sized>(
        &mut self,
        h: &mut H,
        p: &H::P,
        button: i32,
    ) -> Result<()> {
        // `switch (quest.getStage(player)) { default: switch (stage) ... }`.
        self.stage_of(h, p)?;
        let npc = |t: &Self, h: &mut H, lines: &[&str]| t.with_npc(h, p, None, lines);
        let player = |t: &Self, h: &mut H, lines: &[&str]| t.player(h, p, lines);
        match self.stage {
            0 => {
                npc(self, h, &["I am Keli, you have heard of me then?"])?;
                self.stage = 1;
            }
            1 => {
                let famous = format!("Heard of you? You are famous in {}!", h.settings_name()?);
                self.options(
                    h,
                    p,
                    &[
                        &famous,
                        "I have heard a little, but I think Katrine is tougher.",
                        "I have heard rumours that you kill people.",
                        "No I have never really heard of you.",
                    ],
                )?;
                self.stage = 2;
            }
            2 => match button {
                1 => {
                    let famous = format!("You are famous in {}!", h.settings_name()?);
                    player(
                        self,
                        h,
                        &[
                            "The great Lady Keli, of course I have heard of you.",
                            &famous,
                        ],
                    )?;
                    self.stage = 10;
                }
                2 => {
                    player(self, h, &["I think Katrine is tougher."])?;
                    self.stage = 20;
                }
                3 => {
                    player(self, h, &["I have heard rumours that you kill people."])?;
                    self.stage = 30;
                }
                4 => {
                    player(self, h, &["No I have never really heard of you."])?;
                    self.stage = 40;
                }
                _ => {}
            },
            10 => {
                npc(
                    self,
                    h,
                    &[
                        "That's very kind of you to say. Reputations are",
                        "not easily earned. I have managed to succeed",
                        "where many fail.",
                    ],
                )?;
                self.stage = 11;
            }
            11 => {
                self.options(
                    h,
                    p,
                    &[
                        "I think Katrine is still tougher.",
                        "What is your latest plan then?",
                        "You must have trained a lot for this work.",
                        "I should not disturb someone as tough as you.",
                    ],
                )?;
                self.stage = 12;
            }
            12 => match button {
                1 => {
                    player(self, h, &["I think Katrine is tougher."])?;
                    self.stage = 20;
                }
                2 => {
                    player(
                        self,
                        h,
                        &[
                            "What is your latest plan then? Of course, you need",
                            "not go into specific details.",
                        ],
                    )?;
                    self.stage = 22;
                }
                3 => {
                    player(self, h, &["You must have trained a lot for this work."])?;
                    self.stage = 25;
                }
                4 => {
                    player(self, h, &["I should not disturb someone as tough as you."])?;
                    self.stage = 27;
                }
                _ => {}
            },
            20 => {
                npc(
                    self,
                    h,
                    &[
                        "Well you can think that all you like. I know those",
                        "blackarm cowards dare not leave the city. Out here, I",
                        "am the toughest. You can tell them that! Now get out of",
                        "my sight, before I call my guards.",
                    ],
                )?;
                self.stage = 21;
            }
            21 | 26 | 28 | 31 | 41 | 63 => self.end(h, p)?,
            22 => {
                npc(
                    self,
                    h,
                    &[
                        "Well, I can tell you I have a valuable prisoner here",
                        "in my cells.",
                    ],
                )?;
                self.stage = 23;
            }
            23 => {
                npc(
                    self,
                    h,
                    &[
                        "I can expect a high reward to be paid very soon for",
                        "this guy. I can't tell you who he is, but he is a lot",
                        "colder now.",
                    ],
                )?;
                self.stage = 24;
            }
            24 => {
                player(self, h, &["You must have been very skillful."])?;
                self.stage = 50;
            }
            50 => {
                npc(
                    self,
                    h,
                    &["Yes. I did most of the work. We had to grab the Pr..."],
                )?;
                self.stage = 51;
            }
            51 => {
                npc(
                    self,
                    h,
                    &[
                        "Er, we had to grab him without his ten bodyguards",
                        "noticing. It was a stroke of genius.",
                    ],
                )?;
                self.stage = 52;
            }
            52 => {
                player(
                    self,
                    h,
                    &["Can you be sure they will not try to get him out?"],
                )?;
                self.stage = 53;
            }
            53 => {
                npc(
                    self,
                    h,
                    &[
                        "There is no way to release him. The only key to the",
                        "door is on a chain around my neck and the locksmith",
                        "who made the lock died suddenly when he had finished.",
                    ],
                )?;
                self.stage = 54;
            }
            54 => {
                npc(
                    self,
                    h,
                    &["There is not another key like this in the world."],
                )?;
                self.stage = 55;
            }
            55 => {
                player(
                    self,
                    h,
                    &[
                        "Could I see the key please? Just for a moment. It",
                        "would be something I can tell my grandchildren. When",
                        "you are even more famous than you are now.",
                    ],
                )?;
                self.stage = 56;
            }
            56 => {
                npc(
                    self,
                    h,
                    &[
                        "As you put it that way I am sure you can see it. You",
                        "cannot steal the key, it is on a Runite chain.",
                    ],
                )?;
                self.stage = 57;
            }
            57 => {
                h.send_dialogue(
                    p,
                    &["Keli shows you a small key on a strong looking chain."],
                )?;
                self.stage = 58;
            }
            58 => {
                if h.remove(p, SOFT_CLAY, 1, true)? {
                    if !h.add(p, KEY_PRINT, 1)? {
                        h.ground_create(p, KEY_PRINT, 1)?;
                    }
                    player(self, h, &["Could I touch the key for a moment please?"])?;
                    self.stage = 59;
                } else {
                    npc(self, h, &["There, run along now I am very busy."])?;
                    self.stage = 63;
                }
            }
            59 => {
                npc(self, h, &["Only for a moment then."])?;
                self.stage = 60;
            }
            60 => {
                h.send_dialogue(
                    p,
                    &[
                        "You put a piece of your soft clay in your hand. As you touch the",
                        "key, you take an imprint of it.",
                    ],
                )?;
                self.stage = 61;
            }
            61 => {
                player(
                    self,
                    h,
                    &["Thank you so much, you are too kind, o great Keli."],
                )?;
                self.stage = 62;
            }
            62 => {
                npc(
                    self,
                    h,
                    &["You are welcome, run along now, I am very busy."],
                )?;
                self.stage = 63;
            }
            25 => {
                npc(
                    self,
                    h,
                    &[
                        "I have used a sword since I was a small girl. I stabbed",
                        "three people before I was 6 years old.",
                    ],
                )?;
                self.stage = 26;
            }
            27 => {
                npc(
                    self,
                    h,
                    &[
                        "I need to do a lot of work, goodbye. When you get a",
                        "little tougher, maybe I will give you a job.",
                    ],
                )?;
                self.stage = 28;
            }
            30 => {
                npc(
                    self,
                    h,
                    &[
                        "There's always someone ready to spread rumours. I",
                        "hear all sort of ridiculous things these days.",
                    ],
                )?;
                self.stage = 31;
            }
            40 => {
                npc(
                    self,
                    h,
                    &[
                        "You must be new to this land then. EVERYONE",
                        "knows of Lady Keli and her prowess with the sword.",
                    ],
                )?;
                self.stage = 41;
            }
            _ => {}
        }
        Ok(())
    }

    /// AggieDialogue's `make(dye)`.
    fn make<H: Host<N = N, O = O> + ?Sized>(&self, h: &mut H) -> Result<()> {
        let n = self.npc.clone().ok_or(Error::Null)?;
        h.animate(&n, AGGIE_ANIMATION)?;
        h.face_location(&n, CAULDRON)
    }

    /// AggieDialogue's `hasIngredients(player)`.
    fn has_ingredients<H: Host<N = N, O = O> + ?Sized>(&self, h: &mut H, p: &H::P) -> Result<bool> {
        for (id, amount) in PASTE_SOLIDS {
            if !h.contains_item(p, id, amount)? {
                return Ok(false);
            }
        }
        if !(h.contains_item(p, BUCKET_OF_WATER, 1)? || h.contains_item(p, JUG_OF_WATER, 1)?) {
            return Ok(false);
        }
        Ok(true)
    }

    /// The dye stages 412, 422 and 432.
    #[allow(clippy::too_many_arguments)]
    fn dye<H: Host<N = N, O = O> + ?Sized>(
        &mut self,
        h: &mut H,
        p: &H::P,
        (id, amount): (i32, i32),
        dye: i32,
        handed: &str,
        missing: &str,
        next: i32,
    ) -> Result<()> {
        if h.contains_item(p, COINS, 5)? && h.contains_item(p, id, amount)? {
            h.remove(p, COINS, 5, true)?;
            h.remove(p, id, amount, true)?;
            h.add(p, dye, 1)?;
            self.make(h)?;
            h.send_item_message(p, dye, 1, &[handed])?;
        } else {
            h.send_dialogue(p, &[missing])?;
        }
        self.stage = next;
        Ok(())
    }

    fn aggie_handle<H: Host<N = N, O = O> + ?Sized>(
        &mut self,
        h: &mut H,
        p: &H::P,
        button: i32,
    ) -> Result<()> {
        let npc_null = |t: &Self, h: &mut H, lines: &[&str]| t.with_npc(h, p, None, lines);
        match self.stage {
            0 => {
                // `getStage == 20 || == 30 || == 40 || == 50 || == 60`: one
                // read per comparison until one holds.
                let mut quest_band = false;
                for wanted in [20, 30, 40, 50, 60] {
                    if self.stage_of(h, p)? == wanted {
                        quest_band = true;
                        break;
                    }
                }
                if quest_band {
                    self.options(
                        h,
                        p,
                        &[
                            "Could you think of a way to make skin paste?",
                            "What could you make for me?",
                            "Cool, do you turn people into frogs?",
                            "You mad old witch, you can't help me.",
                            "Can you make dyes for me please?",
                        ],
                    )?;
                    self.stage = 720;
                    return Ok(());
                }
                self.options(
                    h,
                    p,
                    &[
                        "What could you make for me?",
                        "Cool, do you turn people into frogs?",
                        "You mad old witch, you can't help me.",
                        "Can you make dyes for me please?",
                    ],
                )?;
                self.stage = 1;
            }
            720 => match button {
                1 => {
                    self.player(h, p, &["Could you think of a way to make skin paste?"])?;
                    self.stage = 721;
                }
                2..=5 => self.aggie_topic(h, p, button - 1)?,
                _ => {}
            },
            721 => {
                if !self.has_ingredients(h, p)? {
                    npc_null(
                        self,
                        h,
                        &[
                            "Why it's one of my most popular potions. The women",
                            "here, they like to have smooth looking skin. And I must",
                            "admit, some of the men buy it as well.",
                        ],
                    )?;
                    self.stage = 722;
                } else {
                    npc_null(
                        self,
                        h,
                        &[
                            "Yes I can, I see you already have the ingredients.",
                            "Would you like me to mix some for you now?",
                        ],
                    )?;
                    self.stage = 726;
                }
            }
            722 => {
                npc_null(self, h, &["I can make it for you, just get me what's needed."])?;
                self.stage = 723;
            }
            723 => {
                self.player(h, p, &["What do you need to make it?"])?;
                self.stage = 724;
            }
            724 => {
                npc_null(
                    self,
                    h,
                    &[
                        "Well dearie, you need a base for the paste. That's a",
                        "mix of ash, flour and water. Then you need redberries",
                        "to colour it as you want. Bring me those four items",
                        "and I will make you some.",
                    ],
                )?;
                self.stage = 725;
            }
            725 | 730 | 736 | 413 | 423 | 433 | 34 | 33 | 11 => self.end(h, p)?,
            726 => {
                self.options(
                    h,
                    p,
                    &[
                        "Yes please. Mix me some skin paste.",
                        "No thank you, I don't need any skin paste right now.",
                    ],
                )?;
                self.stage = 727;
            }
            727 => match button {
                1 => {
                    self.player_as(h, p, Expr::HalfGuilty, &["Yes please. Mix me some skin paste."])?;
                    self.stage = 731;
                }
                2 => {
                    self.player_as(
                        h,
                        p,
                        Expr::HalfGuilty,
                        &["No thank you, I don't need any skin paste right now."],
                    )?;
                    self.stage = 729;
                }
                _ => {}
            },
            729 => {
                self.npc(h, p, &["Okay dearie, that's always your choice."])?;
                self.stage = 730;
            }
            731 => {
                self.npc(h, p, &["That should be simple. Hand the things to Aggie then."])?;
                self.stage = 732;
            }
            732 => {
                if remove_all(h, p, &PASTE_SOLIDS)?
                    && (h.remove(p, BUCKET_OF_WATER, 1, true)?
                        || h.remove(p, JUG_OF_WATER, 1, true)?)
                {
                    h.send_dialogue(
                        p,
                        &[
                            "You hand the ash, flour, water and redberries to Aggie.",
                            "Aggie tips the ingredients into a cauldron",
                            "and mutters some words.",
                        ],
                    )?;
                    self.stage = 733;
                }
            }
            733 => {
                self.npc(
                    h,
                    p,
                    &[
                        "Tourniquet, Fenderbaum, Tottenham, marshmaallow,",
                        "MarbleArch.",
                    ],
                )?;
                self.stage = 734;
            }
            734 => {
                if h.add(p, PASTE, 1)? {
                    h.send_dialogue(p, &["Aggie hands you the skin paste."])?;
                    self.stage = 735;
                }
            }
            735 => {
                self.npc(
                    h,
                    p,
                    &[
                        "There you go dearie, your skin potion. That will make",
                        "you look good at the Varrock dances.",
                    ],
                )?;
                self.stage = 736;
            }
            1 => {
                if (1..=4).contains(&button) {
                    self.aggie_topic(h, p, button)?;
                }
            }
            40 => {
                h.send_dialogues(
                    p,
                    Speaker::Npc(self.npc.clone().ok_or(Error::Null)?),
                    Some(Expr::Asking),
                    &["What sort of dye would you like? Red, yellow or blue?"],
                )?;
                self.stage = 41;
            }
            41 => {
                self.options(h, p, &DYES)?;
                self.stage = 42;
            }
            42 => match button {
                1 => {
                    self.player_as(h, p, Expr::Asking, &["What do you need to make red dye?"])?;
                    self.stage = 410;
                }
                2 => {
                    self.player_as(h, p, Expr::Asking, &["What do you need to make yellow dye?"])?;
                    self.stage = 420;
                }
                3 => {
                    self.player_as(h, p, Expr::Asking, &["What do you need to make blue dye?"])?;
                    self.stage = 430;
                }
                _ => {}
            },
            430 => {
                npc_null(self, h, &["2 woad leaves and 5 coins to you."])?;
                self.stage = 431;
            }
            431 => {
                self.player_as(h, p, Expr::Neutral, &["Okay, make me some blue dye please."])?;
                self.stage = 432;
            }
            432 => self.dye(
                h,
                p,
                (WOAD_LEAVES, 2),
                BLUE_DYE,
                "You hand the woad leaves and payment to Aggie. Aggie produces a blue bottle and hands it to you.",
                "You need 2 woad leaves and 5 coins.",
                413,
            )?,
            420 => {
                npc_null(
                    self,
                    h,
                    &[
                        "Yellow is a strange colour to get, comes from onion",
                        "skins. I need 2 onions and 5 coins to make yellow dye.",
                    ],
                )?;
                self.stage = 421;
            }
            421 => {
                self.player_as(h, p, Expr::Neutral, &["Okay, make me some yellow dye please."])?;
                self.stage = 422;
            }
            422 => self.dye(
                h,
                p,
                (ONIONS, 2),
                YELLOW_DYE,
                "You hand the onions and payment to Aggie. Aggie produces a yellow bottle and hands it to you.",
                "You need 2 onions and 5 coins.",
                423,
            )?,
            410 => {
                npc_null(self, h, &["3 lots of redberries and 5 coins to you."])?;
                self.stage = 411;
            }
            411 => {
                self.player_as(h, p, Expr::Neutral, &["Okay, make me some red dye please."])?;
                self.stage = 412;
            }
            412 => self.dye(
                h,
                p,
                (REDBERRIES, 3),
                RED_DYE,
                "You hand the berries and payment to Aggie. Aggie produces a red bottle and hands it to you.",
                "You need 3 redberrie leaves and 5 coins.",
                413,
            )?,
            30 => {
                npc_null(self, h, &["Oh, you like to call a witch names do you?"])?;
                self.stage = 31;
            }
            31 => {
                if h.remove(p, COINS, 20, true)? {
                    h.send_item_message(
                        p,
                        COINS,
                        20,
                        &["Aggie waves her hands about, and you seem to be 20", "coins poorer."],
                    )?;
                    self.stage = 32;
                } else {
                    npc_null(
                        self,
                        h,
                        &[
                            "You should be careful about insulting a witch. You",
                            "never know what shape you could wake up in.",
                        ],
                    )?;
                    self.stage = 34;
                }
            }
            32 => {
                npc_null(
                    self,
                    h,
                    &[
                        "That's a fine for insulting a witch. You should learn",
                        "some respect.",
                    ],
                )?;
                self.stage = 33;
            }
            20 => {
                npc_null(
                    self,
                    h,
                    &[
                        "Oh, not for years, but if you meet a talking chicken,",
                        "you have probably met the professor in the manor north",
                        "of here. A few years ago it was flying fish. That",
                        "machine is a menace.",
                    ],
                )?;
                self.stage = 11;
            }
            10 => {
                npc_null(
                    self,
                    h,
                    &[
                        "I mostly make what I find pretty. I sometimes",
                        "make dye for the women's clothes to brighten the place",
                        "up. I can make red, yellow and blue dyes. If you'd like",
                        "some, just bring me the appropriate ingredients.",
                    ],
                )?;
                self.stage = 11;
            }
            _ => {}
        }
        Ok(())
    }

    /// Stage 1's options (and 720's after the paste): 1 make, 2 frogs,
    /// 3 the insult, 4 dyes.
    fn aggie_topic<H: Host<N = N, O = O> + ?Sized>(
        &mut self,
        h: &mut H,
        p: &H::P,
        topic: i32,
    ) -> Result<()> {
        match topic {
            1 => {
                self.player(h, p, &["What could you make for me?"])?;
                self.stage = 10;
            }
            2 => {
                self.player(h, p, &["Cool, do you turn people into frogs?"])?;
                self.stage = 20;
            }
            3 => {
                self.player_as(
                    h,
                    p,
                    Expr::Furious,
                    &["You mad old witch, you can't help me."],
                )?;
                self.stage = 30;
            }
            4 => {
                self.player_as(h, p, Expr::Asking, &["Can you make dyes for me please?"])?;
                self.stage = 40;
            }
            _ => {}
        }
        Ok(())
    }
}
