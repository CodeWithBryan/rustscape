//! `GardenObjectsPlugin.OsmanDialogue`: Prince Ali Rescue's Osman (924,
//! 5282), the quest's stages and the sq'irk talk with its reward.
use super::{
    BRONZE_BAR, Error, FRUITS, Host, JUICES, KEY_PRINT, PASTE, ROPE, Result, SKIRT, Speaker,
    THIEVING, Talk, YELLOW_WIG, for_juice,
};

const SQIRK_QUESTIONS: [&str; 5] = [
    "Where do I get sq'irks?",
    "Why can't you get the sq'irks yourself?",
    "How should I squeeze the fruit?",
    "Is there a reward for getting these sq'irks?",
    "What's so good about sq'irk juice then?",
];

impl<N: Clone> Talk<N> {
    /// `interpreter.sendDialogues(npc, null, ...)`.
    fn osman_npc<H: Host<N = N> + ?Sized>(
        &self,
        h: &mut H,
        p: &H::P,
        lines: &[&str],
    ) -> Result<()> {
        self.with_npc(h, p, None, lines)
    }
    /// `interpreter.sendDialogues(player, null, ...)`.
    fn osman_player<H: Host<N = N> + ?Sized>(
        &self,
        h: &mut H,
        p: &H::P,
        lines: &[&str],
    ) -> Result<()> {
        h.send_dialogues(p, Speaker::Player, None, lines)
    }

    pub(super) fn osman_open<H: Host<N = N> + ?Sized>(
        &mut self,
        h: &mut H,
        p: &H::P,
    ) -> Result<bool> {
        self.quest = true;
        match h.quest_stage(p)? {
            100 => {
                self.osman_player(h, p, &["I'd like to talk about sq'irks."])?;
                self.stage = 0;
                return Ok(true);
            }
            60 => {
                self.osman_npc(
                    h,
                    p,
                    &[
                        "The prince is safe on his way home with Leela.",
                        "You can pick up your payment from the chancellor.",
                    ],
                )?;
                self.stage = 0;
                return Ok(true);
            }
            40 | 50 => {
                self.osman_npc(h, p, &["Speak to Leela for any further instructions."])?;
                self.stage = 0;
            }
            30 => {
                self.osman_player(h, p, &["Can you tell me what I still need to get?"])?;
                self.stage = 0;
            }
            20 => {
                if !h.contains_item(p, KEY_PRINT, 1)? {
                    self.osman_player(h, p, &["Can you tell me what I need to get?"])?;
                } else if !h.contains_item(p, BRONZE_BAR, 1)? && h.contains_item(p, KEY_PRINT, 1)? {
                    self.osman_npc(
                        h,
                        p,
                        &[
                            "Good, you have the print of the key. Get a bar of",
                            "bronze, too, and I can get the key mad.",
                        ],
                    )?;
                    self.stage = 70;
                } else {
                    self.osman_npc(h, p, &["Well done; we can make the key now."])?;
                    self.stage = 80;
                }
                return Ok(true);
            }
            10 => self.osman_player(
                h,
                p,
                &["The chancellor trusts me. I have come for instructions."],
            )?,
            0 => self.osman_player(h, p, &["I'd like to talk about sq'irks."])?,
            _ => {}
        }
        self.stage = 0;
        Ok(true)
    }

    pub(super) fn osman_handle<H: Host<N = N> + ?Sized>(
        &mut self,
        h: &mut H,
        p: &H::P,
        button: i32,
    ) -> Result<()> {
        // `quest!!`: null when `open` failed at the NPC's cast.
        if !self.quest {
            return Err(Error::Null);
        }
        match h.quest_stage(p)? {
            100 | 0 => self.handle_sqirks(h, p, button),
            60 | 40 | 50 => self.end(h, p),
            30 => self.stage_30(h, p),
            20 => self.stage_20(h, p, button),
            10 => self.stage_10(h, p, button),
            _ => Ok(()),
        }
    }

    fn stage_30<H: Host<N = N> + ?Sized>(&mut self, h: &mut H, p: &H::P) -> Result<()> {
        match self.stage {
            82 | 16 | 21 => self.end(h, p)?,
            0 => {
                self.osman_npc(h, p, &["You can collect the key from Leela."])?;
                self.stage = 11;
            }
            11 => {
                if h.contains_item(p, YELLOW_WIG, 1)? {
                    self.osman_npc(h, p, &["The wig you have got, well done."])?;
                    self.item_count += 1;
                } else {
                    self.osman_npc(
                        h,
                        p,
                        &[
                            "You need a wig, maybe made from wool. If you find",
                            "someone who can work with wool ask them about it.",
                            "There's a witch nearby may be able to help you dye it.",
                        ],
                    )?;
                }
                self.stage = 12;
            }
            12 => {
                if h.contains_item(p, SKIRT, 1)? {
                    self.osman_npc(h, p, &["You have got the skirt, good."])?;
                    self.item_count += 1;
                } else {
                    self.osman_npc(
                        h,
                        p,
                        &["You will need to get a pink skirt, same as Keli's."],
                    )?;
                }
                self.stage = 13;
            }
            13 => {
                if h.contains_item(p, PASTE, 1)? {
                    self.osman_npc(
                        h,
                        p,
                        &[
                            "You have the skin paint, well done. I thought you would",
                            "struggle to make that.",
                        ],
                    )?;
                    self.item_count += 1;
                } else {
                    self.osman_npc(
                        h,
                        p,
                        &[
                            "We still need something to colour the Prince's skin",
                            "lighter. There's a witch close to here. She knows about",
                            "many things. She may know some way to make the",
                            "skin lighter.",
                        ],
                    )?;
                }
                self.stage = if self.item_count == 3 { 14 } else { 15 };
            }
            14 => {
                self.osman_npc(h, p, &["You do have everything for the disguise."])?;
                self.stage = 15;
            }
            15 => {
                if h.contains_item(p, ROPE, 1)? {
                    self.osman_npc(
                        h,
                        p,
                        &[
                            "You have the rope I see, to tie up Keli. That will be the",
                            "most dangerous part of the plan.",
                        ],
                    )?;
                } else {
                    self.osman_npc(
                        h,
                        p,
                        &[
                            "You will still need some rope to tie up Keli, of course. I",
                            "heard that there's a good rope maker around here.",
                        ],
                    )?;
                }
                self.stage = 16;
            }
            20 => {
                self.osman_npc(
                    h,
                    p,
                    &[
                        "Yes, that is most important. There is no way you can",
                        "get the real key. It is on a chain around Keli's neck.",
                        "Almost impossible to steal.",
                    ],
                )?;
                self.stage = 21;
            }
            _ => {}
        }
        Ok(())
    }

    /// The instructions both stage 10 and stage 20 give (their stages 10
    /// to 26); `false` for any other stage.
    fn instructions<H: Host<N = N> + ?Sized>(
        &mut self,
        h: &mut H,
        p: &H::P,
        button: i32,
    ) -> Result<bool> {
        match self.stage {
            10 => {
                self.osman_npc(
                    h,
                    p,
                    &[
                        "The prince is guarded by some stupid guards and a",
                        "clever woman. The woman is our only way to get the",
                        "prince out. Only she can walk freely about the area.",
                    ],
                )?;
                self.stage = 11;
            }
            11 => {
                self.osman_npc(
                    h,
                    p,
                    &[
                        "I think you will need to tie her up. One coil of rope",
                        "should do for that. Then, disguise the prince as her to",
                        "get him out without suspicion.",
                    ],
                )?;
                self.stage = 12;
            }
            12 => {
                self.osman_player(h, p, &["How good must the disguise be?"])?;
                self.stage = 13;
            }
            13 => {
                self.osman_npc(
                    h,
                    p,
                    &[
                        "Only enough to fool the guards at a distance. Get a",
                        "skirt like hers. Same colour, same style. We will only",
                        "have a short time.",
                    ],
                )?;
                self.stage = 14;
            }
            14 => {
                self.osman_npc(
                    h,
                    p,
                    &[
                        "Get a blonde wig, too. that is up to you to make or",
                        "find. Something to colour the skin of the prince.",
                    ],
                )?;
                self.stage = 15;
            }
            15 => {
                self.osman_npc(
                    h,
                    p,
                    &[
                        "My daughter and top spy, Leela, can help you. She has",
                        "sent word that she has discovered where they are",
                        "keeping the prince.",
                    ],
                )?;
                self.stage = 16;
            }
            16 => {
                self.osman_npc(
                    h,
                    p,
                    &[
                        "It's near Draynor Village. She is lurking somewhere",
                        "near there now.",
                    ],
                )?;
                self.stage = 17;
            }
            17 => {
                h.set_quest_stage(p, 20)?;
                h.send_options(
                    p,
                    "Select an Option",
                    &[
                        "Explain the first thing again.",
                        "What is the second thing you need?",
                        "Okay, I better go find some things.",
                    ],
                )?;
                self.stage = 50;
            }
            20 => {
                self.osman_npc(
                    h,
                    p,
                    &[
                        "We need the key, or we need a copy made. If you can",
                        "get some soft clay then you can copy the key...",
                    ],
                )?;
                self.stage = 21;
            }
            21 => {
                self.osman_npc(
                    h,
                    p,
                    &[
                        "...If you can convince Lady Keli to show it to you",
                        "for a moment. She is very boastful.",
                        "It should not be too hard.",
                    ],
                )?;
                self.stage = 22;
            }
            22 => {
                self.osman_npc(h, p, &["Bring the imprint to me, with a bar of bronze."])?;
                self.stage = 23;
            }
            23 => {
                h.set_quest_stage(p, 20)?;
                h.send_options(
                    p,
                    "Select an Option",
                    &[
                        "What is the first thing I must do?",
                        "What exactly is the second thing you need?",
                        "Okay, I better go find some things.",
                    ],
                )?;
                self.stage = 24;
            }
            24 => match button {
                1 => {
                    self.osman_player(h, p, &["What is the first thing I must do?"])?;
                    self.stage = 10;
                }
                2 => {
                    self.osman_player(h, p, &["What exactly is the second thing I must do?"])?;
                    self.stage = 20;
                }
                3 => {
                    self.osman_player(h, p, &["Okay, I better go find some things."])?;
                    self.stage = 25;
                }
                _ => {}
            },
            25 => {
                self.osman_npc(
                    h,
                    p,
                    &[
                        "May good luck travel with you. Don't forget to find",
                        "Leela. It can't be done without her help.",
                    ],
                )?;
                self.stage = 26;
            }
            26 => self.end(h, p)?,
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn stage_20<H: Host<N = N> + ?Sized>(
        &mut self,
        h: &mut H,
        p: &H::P,
        button: i32,
    ) -> Result<()> {
        match self.stage {
            80 => {
                h.send_dialogue(p, &["Osman takes the key imprint and the bronze bar."])?;
                self.stage = 81;
            }
            81 => {
                if h.remove(p, BRONZE_BAR, 1)? && h.remove(p, KEY_PRINT, 1)? {
                    self.osman_npc(h, p, &["Pick the key up from Leela."])?;
                    h.set_quest_stage(p, 30)?;
                    self.stage = 82;
                }
            }
            82 | 71 | 2 => self.end(h, p)?,
            70 => {
                self.osman_player(h, p, &["I will get one and come back."])?;
                self.stage = 71;
            }
            0 => {
                self.osman_npc(
                    h,
                    p,
                    &[
                        "A print of the key in soft clay and a bronze bar.",
                        "Then, collect the key from Leela.",
                    ],
                )?;
                self.stage = 1;
            }
            1 => {
                self.osman_npc(
                    h,
                    p,
                    &[
                        "When you have the full disguise talk to",
                        "Leela and she will help you with the rest.",
                    ],
                )?;
                self.stage = 2;
            }
            50 => match button {
                1 => {
                    self.osman_player(h, p, &["Explain the first thing again."])?;
                    self.stage = 10;
                }
                2 => {
                    self.osman_player(h, p, &["What is the second thing you need?"])?;
                    self.stage = 20;
                }
                3 => {
                    self.osman_player(h, p, &["Okay, I better go find some things."])?;
                    self.stage = 25;
                }
                _ => {}
            },
            _ => {
                self.instructions(h, p, button)?;
            }
        }
        Ok(())
    }

    fn stage_10<H: Host<N = N> + ?Sized>(
        &mut self,
        h: &mut H,
        p: &H::P,
        button: i32,
    ) -> Result<()> {
        match self.stage {
            0 => {
                self.osman_npc(
                    h,
                    p,
                    &[
                        "Our prince is captive by the Lady Keli. We just need",
                        "to make the rescue. There are two things we need",
                        "you to do.",
                    ],
                )?;
                self.stage = 1;
            }
            1 => {
                h.send_options(
                    p,
                    "Select an Option",
                    &[
                        "What is the first thing I must do?",
                        "What is the second thing you need?",
                    ],
                )?;
                self.stage = 3;
            }
            3 => match button {
                1 => {
                    self.osman_player(h, p, &["What is the first thing I must do?"])?;
                    self.stage = 10;
                }
                2 => {
                    self.osman_player(h, p, &["What is the second thing you need?"])?;
                    self.stage = 20;
                }
                _ => {}
            },
            _ => {
                self.instructions(h, p, button)?;
            }
        }
        Ok(())
    }

    fn has_sqirk_fruit<H: Host<N = N> + ?Sized>(&self, h: &mut H, p: &H::P) -> Result<bool> {
        for id in FRUITS {
            if h.contains(p, id, 1)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
    fn has_sqirk_juice<H: Host<N = N> + ?Sized>(&self, h: &mut H, p: &H::P) -> Result<bool> {
        for id in JUICES {
            if h.contains(p, id, 1)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
    /// The `experience` getter: every juice taken, its reward summed.
    fn experience<H: Host<N = N> + ?Sized>(&self, h: &mut H, p: &H::P) -> Result<f64> {
        let mut total = 0.0;
        for id in JUICES {
            let Some(def) = for_juice(id) else { continue };
            let amount = h.amount(p, id)?;
            total += f64::from(amount) * def.osman_exp;
            h.remove(p, id, amount)?;
        }
        h.refresh(p)?;
        Ok(total)
    }

    fn sqirk_menu<H: Host<N = N> + ?Sized>(&mut self, h: &mut H, p: &H::P) -> Result<()> {
        h.send_options(p, "Select an Option", &SQIRK_QUESTIONS)?;
        self.stage = 200;
        Ok(())
    }

    /// `handleSqirks(buttonId)`.
    fn handle_sqirks<H: Host<N = N> + ?Sized>(
        &mut self,
        h: &mut H,
        p: &H::P,
        button: i32,
    ) -> Result<()> {
        match self.stage {
            0 => {
                let has = self.has_sqirk_fruit(h, p)? || self.has_sqirk_juice(h, p)?;
                if !has {
                    self.sqirk_menu(h, p)?;
                } else {
                    let line = if self.has_sqirk_juice(h, p)? {
                        "I have some sq'riks juice for you."
                    } else {
                        "I have some sq'irks for you."
                    };
                    self.player(h, p, &[line])?;
                    self.stage = 300;
                }
            }
            300 => {
                if self.has_sqirk_juice(h, p)? {
                    let exp = self.experience(h, p)?;
                    h.add_experience(p, THIEVING, exp)?;
                    let text = format!(
                        "you ( {} Thieving experience points )",
                        rs09_game_core::java_double::format(exp)
                    );
                    h.send_dialogue(
                        p,
                        &[
                            "Osman imparts some Thieving advice to",
                            &text,
                            "as a reward for the sq'irk juice.",
                        ],
                    )?;
                    self.stage = 304;
                } else {
                    self.npc(
                        h,
                        p,
                        &[
                            "Uh, thanks, but is there any chance that you",
                            "could squeeze the fruit into a glass for me?",
                        ],
                    )?;
                    self.stage = 301;
                }
            }
            301 => {
                h.send_options(
                    p,
                    "Select an Option",
                    &[
                        "How should I squeeze the fruit?",
                        "Can't you do that yourself?",
                    ],
                )?;
                self.stage = 302;
            }
            302 => match button {
                1 => {
                    self.player(h, p, &["How should I squeeze the fruit?"])?;
                    self.stage = 130;
                }
                2 => {
                    self.player(h, p, &["Can't you do that yourself?"])?;
                    self.stage = 303;
                }
                _ => {}
            },
            304 | 99 => self.end(h, p)?,
            303 => {
                self.player(
                    h,
                    p,
                    &[
                        "I only carry knives or other such devices on me",
                        "when I'm on the job.",
                    ],
                )?;
                self.stage = 119;
            }
            200 => {
                let next = match button {
                    1 => 110,
                    2 => 120,
                    3 => 130,
                    4 => 140,
                    5 => 150,
                    _ => return Ok(()),
                };
                self.osman_player(h, p, &[SQIRK_QUESTIONS[(button - 1) as usize]])?;
                self.stage = next;
            }
            110 => {
                self.npc(
                    h,
                    p,
                    &[
                        "There is a sorceress near the south-eastern edge of Al",
                        "Kharid who grows them. Once upon a time, we",
                        "considered each other friends.",
                    ],
                )?;
                self.stage = 111;
            }
            111 => {
                self.player(h, p, &["What happened?"])?;
                self.stage = 112;
            }
            112 => {
                self.npc(
                    h,
                    p,
                    &["We fell out, and now she won't give me any more", "fruit."],
                )?;
                self.stage = 113;
            }
            113 => {
                self.player(
                    h,
                    p,
                    &["So all I have to do is ask her for some fruit for you?"],
                )?;
                self.stage = 114;
            }
            114 => {
                self.npc(
                    h,
                    p,
                    &[
                        "I doubt it will be that easy. She is not renowned for",
                        "her generosity and is very secretive about her garden's",
                        "location.",
                    ],
                )?;
                self.stage = 115;
            }
            115 => {
                self.player(h, p, &["Oh come on, it should be easy enough to find."])?;
                self.stage = 116;
            }
            116 => {
                self.npc(
                    h,
                    p,
                    &[
                        "Her garden has remained hidden even to me - the chief",
                        "spy of Al Kharid. I believe her garden must be hidden",
                        "by magical means.",
                    ],
                )?;
                self.stage = 117;
            }
            117 => {
                self.player(
                    h,
                    p,
                    &[
                        "This should be an interesting task. How many sq'irks do",
                        "you want?",
                    ],
                )?;
                self.stage = 118;
            }
            118 => {
                self.npc(
                    h,
                    p,
                    &[
                        "I'll reward you for as many as you can get your",
                        "hands on, but could you please squeeze the fruit into a",
                        "glass first?",
                    ],
                )?;
                self.stage = 119;
            }
            119 => {
                h.send_options(
                    p,
                    "Select an Option",
                    &[
                        "I've another question about sq'irks.",
                        "Thanks for the information.",
                    ],
                )?;
                self.stage = 98;
            }
            98 => match button {
                1 => self.sqirk_menu(h, p)?,
                2 => {
                    self.player(h, p, &["Thanks for the information."])?;
                    self.stage = 99;
                }
                _ => {}
            },
            120 => {
                self.npc(
                    h,
                    p,
                    &[
                        "I may have mentioned that I had a falling out with the",
                        "Sorceress. Well, unsurprisingly, she refuses to give me",
                        "any more of her garden's produce.",
                    ],
                )?;
                self.stage = 119;
            }
            130 => {
                self.npc(
                    h,
                    p,
                    &[
                        "Use a pestle and mortar to squeeze the sr'irks. Make",
                        "sure you have an empty glass with you to collect the",
                        "juice.",
                    ],
                )?;
                self.stage = 119;
            }
            140 => {
                self.npc(
                    h,
                    p,
                    &[
                        "Of course there is. I am a generous man. I'll teach",
                        "you the art of Thieving for your troubles.",
                    ],
                )?;
                self.stage = 141;
            }
            141 => {
                self.player(h, p, &["How much training will you give?"])?;
                self.stage = 142;
            }
            142 => {
                self.npc(
                    h,
                    p,
                    &[
                        "That depends on the quantity and ripeness of the",
                        "sq'irks you put into the juice.",
                    ],
                )?;
                self.stage = 143;
            }
            143 => {
                self.player(h, p, &["That sounds fair enough."])?;
                self.stage = 119;
            }
            150 => {
                self.npc(
                    h,
                    p,
                    &[
                        "Ah it's sweet, sweet nectar for a thief or spy; it makes",
                        "light fingers lighter, fleet feet flightier and comes in four",
                        "different colours for those who are easily amused.",
                    ],
                )?;
                self.stage = 151;
            }
            151 => {
                h.send_dialogue(
                    p,
                    &["Osman starts salivating at the thought of sq'irk juice."],
                )?;
                self.stage = 152;
            }
            152 => {
                self.player(h, p, &["It wouldn't have addictive properties, would it?"])?;
                self.stage = 153;
            }
            153 => {
                self.npc(
                    h,
                    p,
                    &[
                        "It only holds power over those with poor self-control,",
                        "something which I have an abundance of.",
                    ],
                )?;
                self.stage = 154;
            }
            154 => {
                self.player(h, p, &["I see."])?;
                self.stage = 119;
            }
            _ => {}
        }
        Ok(())
    }
}
