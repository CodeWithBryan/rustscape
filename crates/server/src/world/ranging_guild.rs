//! The Ranging Guild's content in `RangingGuildPlugin` other than its
//! scenery handler (which is world::guild_doors): `newInstance`'s
//! registrations, the dialogue plugins it initialises (RangingGuildDoorman
//! 679, GuardDialogue 678, LeatherWorkerDialogue 680, ArmourSalesman 682,
//! TribalWeaponSalesman 692, BowArrowSalesman 683 and CompetitionJudge
//! 693, the archery competition's judge), TowerAdvisor (684-687, a class
//! the plugin never initialises), WarningInterface on 564 (the tower
//! ladder's warning) and ArcheryCompetitionPulse (one shot at a target).
//!
//! Differential corpus: `fixtures/ranging-guild` (oracle/ranging-guild),
//! replayed by `tests/ranging_guild.rs` over this module with the oracle's
//! declared state. Every outside call is a [`Host`] method.

/// The plugin's class (the scan names it; world::guild_doors registers its
/// scenery handler).
pub const CLASS: &str = "content.region.kandarin.seers.handlers.RangingGuildPlugin";
/// `Skills.RANGE`.
pub const RANGE: i32 = 4;
/// `Items.BRONZE_ARROW_882`, `Items.ARCHERY_TICKET_1464`, `Items.COINS_995`.
pub const BRONZE_ARROW: i32 = 882;
pub const TICKET: i32 = 1464;
pub const COINS: i32 = 995;
/// The warning interface the tower ladder opens, and the score interface.
pub const WARNING: i32 = 564;
pub const SCORE: i32 = 325;
/// TowerArcher's ids.
pub const TOWER_ARCHERS: [i32; 4] = [688, 689, 690, 691];
/// The tower's top, where the warning's "climb" puts the player.
pub const TOWER_TOP: [i32; 3] = [2668, 3427, 2];
/// `newInstance`'s scenery handler lines, in order.
pub const SCENERY_KEYS: [(i32, &str); 4] = [
    (2514, "option:open"),
    (2511, "option:climb-up"),
    (2512, "option:climb-down"),
    (2513, "option:fire-at"),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// A ClassCastException (`npc = (NPC) args[0]` of a non-NPC argument).
    Cast,
    /// A NullPointerException.
    Null,
    /// A failure of the binding (a refusal in the live world).
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// The dialogue classes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialogue {
    Doorman,
    Guard,
    LeatherWorker,
    Armour,
    Tribal,
    Bows,
    Judge,
    Advisor,
}
impl Dialogue {
    /// The order `newInstance` initialises them (TowerAdvisor is not).
    pub const REGISTERED: [Dialogue; 7] = [
        Dialogue::Doorman,
        Dialogue::Guard,
        Dialogue::LeatherWorker,
        Dialogue::Armour,
        Dialogue::Tribal,
        Dialogue::Bows,
        Dialogue::Judge,
    ];
    pub fn ids(self) -> &'static [i32] {
        match self {
            Dialogue::Doorman => &[679],
            Dialogue::Guard => &[678],
            Dialogue::LeatherWorker => &[680],
            Dialogue::Armour => &[682],
            Dialogue::Tribal => &[692],
            Dialogue::Bows => &[683],
            Dialogue::Judge => &[693],
            Dialogue::Advisor => &[684, 685, 686, 687],
        }
    }
    /// `getClass().getSimpleName()`.
    pub fn class_name(self) -> &'static str {
        match self {
            Dialogue::Doorman => "RangingGuildDoorman",
            Dialogue::Guard => "GuardDialogue",
            Dialogue::LeatherWorker => "LeatherWorkerDialogue",
            Dialogue::Armour => "ArmourSalesman",
            Dialogue::Tribal => "TribalWeaponSalesman",
            Dialogue::Bows => "BowArrowSalesman",
            Dialogue::Judge => "CompetitionJudge",
            Dialogue::Advisor => "TowerAdvisor",
        }
    }
    /// Whether `open` stores `npc = (NPC) args[0]`.
    fn casts_npc(self) -> bool {
        matches!(
            self,
            Dialogue::Doorman | Dialogue::Armour | Dialogue::Tribal | Dialogue::Bows
        )
    }
}

/// Who speaks in `interpreter.sendDialogues`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Speaker {
    /// The plugin's player.
    Player,
    /// The plugin's NPC (an entity of this id).
    Npc(i32),
    /// `sendDialogues(int id, ...)`: an NPC id.
    Id(i32),
}

/// The FacialExpressions this content names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expr {
    Friendly,
    HalfGuilty,
    OldNormal,
}
impl Expr {
    pub fn name(self) -> &'static str {
        match self {
            Expr::Friendly => "FRIENDLY",
            Expr::HalfGuilty => "HALF_GUILTY",
            Expr::OldNormal => "OLD_NORMAL",
        }
    }
}

/// The player's containers this content reads and changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Held {
    Inventory,
    Equipment,
    Bank,
}
impl Held {
    pub fn name(self) -> &'static str {
        match self {
            Held::Inventory => "inventory",
            Held::Equipment => "equipment",
            Held::Bank => "bank",
        }
    }
}

/// The first argument of `DialogueInterpreter.open(key, args...)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenArg {
    /// An NPC of this id (Talk-to).
    Npc(i32),
    /// No NPC: the interpreter passes the key itself (an Integer).
    Key(i32),
}

/// Everything RangingGuildPlugin's members call outside themselves.
pub trait Host {
    /// A local NPC as the host knows it.
    type Npc;
    /// `SceneryDefinition.forId(id).getHandlers().put(key, this)`.
    fn scenery_handler(&mut self, id: i32, key: &str) -> Result<()>;
    /// `DialoguePlugin.init()`: `DialogueInterpreter.add(id, plugin)`.
    fn add_dialogue(&mut self, id: i32, dialogue: Dialogue) -> Result<()>;
    /// `ComponentDefinition.forId(id).setPlugin(new WarningInterface())`.
    fn warning_plugin(&mut self, id: i32) -> Result<()>;
    /// `ClassScanner.definePlugin(new TowerArcher())`.
    fn define_tower_archer(&mut self, ids: &[i32]) -> Result<()>;

    /// `interpreter.sendDialogues(entity or id, expression, messages)`.
    fn send_dialogues(
        &mut self,
        who: Speaker,
        expression: Option<Expr>,
        lines: &[&str],
    ) -> Result<()>;
    /// `interpreter.sendOptions(title, options)`.
    fn send_options(&mut self, title: &str, options: &[&str]) -> Result<()>;
    /// `interpreter.close()` (DialoguePlugin.end).
    fn close(&mut self) -> Result<()>;
    /// `npc.openShop(player)`.
    fn open_shop(&mut self, npc: i32) -> Result<()>;
    /// `TanningProduct.open(player, npc)`.
    fn tanning_open(&mut self, npc: i32) -> Result<()>;
    /// `Skillcape.isMaster(player, skill)`.
    fn is_master(&mut self, skill: i32) -> Result<bool>;
    /// `Skillcape.purchase(player, skill)`.
    fn purchase(&mut self, skill: i32) -> Result<bool>;

    /// `getAmount(id)` of a container.
    fn amount(&mut self, held: Held, id: i32) -> Result<i32>;
    /// `add(new Item(id, amount))`.
    fn add(&mut self, held: Held, id: i32, amount: i32) -> Result<bool>;
    /// `remove(new Item(id, amount))`.
    fn remove(&mut self, held: Held, id: i32, amount: i32) -> Result<bool>;
    /// `player.sendMessage(text)`.
    fn message(&mut self, text: &str) -> Result<()>;
    /// `player.getPacketDispatch().sendMessage(text)`.
    fn dispatch_message(&mut self, text: &str) -> Result<()>;
    fn archery_targets(&mut self) -> Result<i32>;
    fn set_archery_targets(&mut self, value: i32) -> Result<()>;
    fn archery_total(&mut self) -> Result<i32>;
    fn set_archery_total(&mut self, value: i32) -> Result<()>;
    /// `getAchievementDiaryManager().hasCompletedTask(SEERS_VILLAGE, level, task)`.
    fn diary_completed(&mut self, level: i32, task: i32) -> Result<bool>;
    /// `getAchievementDiaryManager().finishTask(player, SEERS_VILLAGE, level, task)`.
    fn diary_finish(&mut self, level: i32, task: i32) -> Result<()>;
    /// `getSkills().getLevel(skill)`.
    fn level(&mut self, skill: i32) -> Result<i32>;

    /// `ClimbActionHandler.climb(player, null, destination)`.
    fn climb(&mut self, destination: [i32; 3]) -> Result<()>;
    /// `getInterfaceManager().close()`.
    fn close_interface(&mut self) -> Result<()>;
    /// `RegionManager.getLocalNPCs(location)`, with each NPC's id.
    fn local_npcs(&mut self, at: [i32; 3]) -> Result<Vec<(Self::Npc, i32)>>;
    /// `npc.sendChat(text)`.
    fn npc_chat(&mut self, npc: &Self::Npc, text: &str) -> Result<()>;

    /// `getProperties().getAttackSpeed()`.
    fn attack_speed(&mut self) -> Result<i32>;
    /// `getProperties().getBonuses()[14]`.
    fn range_strength(&mut self) -> Result<i32>;
    /// `getPrayer().getSkillBonus(skill)`.
    fn prayer_bonus(&mut self, skill: i32) -> Result<f64>;
    /// `Ammunition.get(ammo).getProjectile().transform(player, at)`, its
    /// `setEndLocation(at)`, `setEndHeight(height)` and `send()`.
    fn fire_projectile(&mut self, ammo: i32, at: [i32; 3], height: i32) -> Result<()>;
    /// `player.animate(new Animation(id))`.
    fn animate(&mut self, id: i32) -> Result<()>;
    /// `player.lock(ticks)`.
    fn lock(&mut self, ticks: i32) -> Result<()>;
    /// `getSkills().addExperience(skill, experience, true)`.
    fn add_experience(&mut self, skill: i32, experience: f64) -> Result<()>;
    /// `player.debug(text)`.
    fn debug(&mut self, text: &str) -> Result<()>;
    /// `RandomFunction.random(max)`.
    fn random(&mut self, max: i32) -> Result<i32>;
    /// `RandomFunction.randomSign(value)`.
    fn random_sign(&mut self, value: i32) -> Result<i32>;
    /// `getInterfaceManager().openComponent(id)`.
    fn open_component(&mut self, id: i32) -> Result<()>;
    /// ContentAPI `setVarp(player, index, value)`.
    fn set_varp(&mut self, index: i32, value: i32) -> Result<()>;
    /// `getPacketDispatch().sendString(text, interface, child)`.
    fn send_string(&mut self, text: &str, interface: i32, child: i32) -> Result<()>;
}

/// `RangingGuildPlugin.newInstance(arg)` after its scenery lines: the
/// dialogues, WarningInterface and TowerArcher, in the original's order.
pub fn new_instance<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    for (id, key) in SCENERY_KEYS {
        h.scenery_handler(id, key)?;
    }
    for d in &Dialogue::REGISTERED[..6] {
        for &id in d.ids() {
            h.add_dialogue(id, *d)?;
        }
    }
    h.warning_plugin(WARNING)?;
    h.add_dialogue(693, Dialogue::Judge)?;
    h.define_tower_archer(&TOWER_ARCHERS)
}

/// One open dialogue plugin: its class, `stage` and `npc` fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Talk {
    pub dialogue: Dialogue,
    pub stage: i32,
    pub npc: Option<i32>,
}
impl Talk {
    pub fn new(dialogue: Dialogue) -> Self {
        Self {
            dialogue,
            stage: 0,
            npc: None,
        }
    }

    /// `npc(messages)`: the NPC field speaking, or the first id without one;
    /// FRIENDLY for ids up to 8591.
    fn npc<H: Host + ?Sized>(&self, h: &mut H, lines: &[&str]) -> Result<()> {
        let (who, id) = match self.npc {
            None => {
                let id = self.dialogue.ids()[0];
                (Speaker::Id(id), id)
            }
            Some(id) => (Speaker::Npc(id), id),
        };
        let expr = if id > 8591 {
            Expr::OldNormal
        } else {
            Expr::Friendly
        };
        h.send_dialogues(who, Some(expr), lines)
    }
    fn player<H: Host + ?Sized>(&self, h: &mut H, lines: &[&str]) -> Result<()> {
        h.send_dialogues(Speaker::Player, None, lines)
    }
    fn options<H: Host + ?Sized>(&self, h: &mut H, options: &[&str]) -> Result<()> {
        h.send_options("Select an Option", options)
    }
    fn shop<H: Host + ?Sized>(&self, h: &mut H) -> Result<()> {
        let npc = self.npc.ok_or(Error::Null)?;
        h.open_shop(npc)
    }

    /// `open(args)`.
    pub fn open<H: Host + ?Sized>(&mut self, h: &mut H, arg: OpenArg) -> Result<bool> {
        if self.dialogue.casts_npc() {
            match arg {
                OpenArg::Npc(id) => self.npc = Some(id),
                OpenArg::Key(_) => return Err(Error::Cast),
            }
        }
        match self.dialogue {
            Dialogue::Doorman => {
                h.send_dialogues(Speaker::Player, Some(Expr::HalfGuilty), &["Hello there."])?;
                self.stage = 0;
            }
            Dialogue::Tribal | Dialogue::Guard | Dialogue::Advisor => {
                let line = if self.dialogue == Dialogue::Advisor {
                    "Hello there, what do you do here?"
                } else {
                    "Hello there."
                };
                self.player(h, &[line])?;
                self.stage = 0;
            }
            Dialogue::LeatherWorker | Dialogue::Bows => {
                self.player(h, &["Hello."])?;
                self.stage = 0;
            }
            Dialogue::Armour => {
                self.player(h, &["Good day to you."])?;
                self.stage = 0;
            }
            Dialogue::Judge => self.judge_open(h)?,
        }
        Ok(true)
    }

    fn judge_open<H: Host + ?Sized>(&mut self, h: &mut H) -> Result<()> {
        if h.amount(Held::Inventory, TICKET)? >= 1000 && !h.diary_completed(1, 7)? {
            self.npc(
                h,
                &[
                    "Wow! I see that you've got yourself a whole load of ",
                    "archery tickets. Well done!",
                ],
            )?;
            h.diary_finish(1, 7)?;
            self.stage = -1;
        } else if h.archery_targets()? > 0 {
            self.npc(h, &["Hello again, do you need reminding of the rules?"])?;
            self.stage = 20;
        } else if h.archery_total()? == 0 {
            self.npc(h, &INVITE)?;
            self.stage = 0;
        } else {
            let reward = h.archery_total()? / 10;
            self.judge_score(h, reward)?;
            h.set_archery_targets(-1)?;
            h.set_archery_total(0)?;
            self.judge_reward(h, reward)?;
            self.stage = 999;
        }
        Ok(())
    }
    /// "Well done. Your score is: ...".
    fn judge_score<H: Host + ?Sized>(&self, h: &mut H, reward: i32) -> Result<()> {
        let first = format!("Well done. Your score is: {}.", h.archery_total()?);
        let second = format!("For that score you will receive {reward} Archery tickets.");
        self.npc(h, &[&first, &second])
    }
    fn judge_reward<H: Host + ?Sized>(&self, h: &mut H, reward: i32) -> Result<()> {
        if !h.add(Held::Inventory, TICKET, reward)? {
            h.add(Held::Bank, TICKET, reward)?;
            h.message("Your reward was sent to your bank.")?;
        }
        Ok(())
    }

    /// `handle(interfaceId, buttonId)`: always true.
    pub fn handle<H: Host + ?Sized>(&mut self, h: &mut H, button: i32) -> Result<bool> {
        match self.dialogue {
            Dialogue::Doorman => match self.stage {
                0 => {
                    let npc = self.npc.ok_or(Error::Null)?;
                    h.send_dialogues(
                        Speaker::Npc(npc),
                        Some(Expr::HalfGuilty),
                        &[
                            "Greetings. If you are an experienced archer, you may",
                            "want to visit the guild here...",
                        ],
                    )?;
                    self.stage = 1;
                }
                1 => h.close()?,
                _ => {}
            },
            Dialogue::Tribal => self.tribal(h, button)?,
            Dialogue::Guard => match self.stage {
                0 => {
                    self.npc(
                        h,
                        &[
                            "Greetings, traveller. Enjoy the time at the Ranging",
                            "Guild.",
                        ],
                    )?;
                    self.stage = 1;
                }
                1 => h.close()?,
                _ => {}
            },
            Dialogue::LeatherWorker => self.leather(h, button)?,
            Dialogue::Armour => self.armour(h, button)?,
            Dialogue::Bows => match self.stage {
                0 => {
                    self.npc(
                        h,
                        &["A fair day, traveller. Would you like to see my wares?"],
                    )?;
                    self.stage = 1;
                }
                1 => {
                    self.options(h, &["Yes please.", "No thanks."])?;
                    self.stage = 2;
                }
                2 => match button {
                    1 => {
                        h.close()?;
                        self.shop(h)?;
                    }
                    2 => h.close()?,
                    _ => {}
                },
                _ => {}
            },
            Dialogue::Judge => self.judge(h, button)?,
            Dialogue::Advisor => self.advisor(h)?,
        }
        Ok(true)
    }

    fn tribal<H: Host + ?Sized>(&mut self, h: &mut H, button: i32) -> Result<()> {
        match self.stage {
            0 => {
                self.npc(
                    h,
                    &[
                        "Greetings, traveller. Are you interested in any throwing",
                        "weapons?",
                    ],
                )?;
                self.stage = 1;
            }
            1 => {
                self.options(h, &["Yes I am.", "Not really."])?;
                self.stage = 2;
            }
            2 => match button {
                1 => {
                    self.player(h, &["Yes I am."])?;
                    self.stage = 10;
                }
                2 => {
                    self.player(h, &["Not really."])?;
                    self.stage = 20;
                }
                _ => {}
            },
            10 => {
                self.npc(h, &["That is a good thing."])?;
                self.stage = 11;
            }
            11 => {
                h.close()?;
                self.shop(h)?;
            }
            20 => {
                self.npc(h, &["No bother to me."])?;
                self.stage = 21;
            }
            21 => h.close()?,
            _ => {}
        }
        Ok(())
    }

    fn leather<H: Host + ?Sized>(&mut self, h: &mut H, button: i32) -> Result<()> {
        match self.stage {
            0 => {
                self.npc(h, &["Can I help you?"])?;
                self.stage = 1;
            }
            1 => {
                self.options(h, &["What do you do here?", "No thanks."])?;
                self.stage = 2;
            }
            2 => match button {
                1 => {
                    self.player(h, &["What do you do here?"])?;
                    self.stage = 10;
                }
                2 => {
                    self.player(h, &["No thanks."])?;
                    self.stage = 20;
                }
                _ => {}
            },
            10 => {
                self.npc(
                    h,
                    &[
                        "Well, I can cure plain cowhides into pieces of leather",
                        "ready for crafting.",
                    ],
                )?;
                self.stage = 11;
            }
            11 => {
                self.npc(
                    h,
                    &[
                        "I work with ordinary, hard or dragonhide leather and",
                        "also snakeskin.",
                    ],
                )?;
                self.stage = 12;
            }
            12 => {
                h.close()?;
                h.tanning_open(680)?;
            }
            20 => {
                self.npc(h, &["Suit yourself."])?;
                self.stage = 21;
            }
            21 => h.close()?,
            _ => {}
        }
        Ok(())
    }

    fn armour<H: Host + ?Sized>(&mut self, h: &mut H, button: i32) -> Result<()> {
        const WHAT: &str = "What do you do here?";
        const SELL: &str = "I'd like to see what you sell.";
        const CAPE: &str = "Can I buy a Skillcape of Range?";
        const ENOUGH: &str = "I've seen enough, thanks.";
        match self.stage {
            0 => {
                self.npc(h, &["And to you. Can I help you?"])?;
                self.stage = 1;
            }
            1 => {
                if h.is_master(RANGE)? {
                    self.options(h, &[WHAT, SELL, CAPE, ENOUGH])?;
                    self.stage = 100;
                } else {
                    self.options(h, &[WHAT, SELL, ENOUGH])?;
                    self.stage = 2;
                }
            }
            2 => match button {
                1 => {
                    self.player(h, &[WHAT])?;
                    self.stage = 10;
                }
                2 => {
                    self.player(h, &[SELL])?;
                    self.stage = 20;
                }
                3 => {
                    self.player(h, &[ENOUGH])?;
                    self.stage = 30;
                }
                _ => {}
            },
            10 => {
                self.npc(
                    h,
                    &[
                        "I am a supplier of leather armours and accessories. Ask",
                        "and I will tell you what I know.",
                    ],
                )?;
                self.stage = 11;
            }
            11 => {
                self.options(
                    h,
                    &[
                        "Tell me about your armours.",
                        "Tell me about your accessories.",
                        ENOUGH,
                    ],
                )?;
                self.stage = 12;
            }
            12 => match button {
                1 => {
                    self.player(h, &["Tell me about your armours."])?;
                    self.stage = 13;
                }
                2 => {
                    self.player(h, &["Tell me about your accessories."])?;
                    self.stage = 15;
                }
                3 => {
                    self.player(h, &[ENOUGH])?;
                    self.stage = 30;
                }
                _ => {}
            },
            13 => {
                self.npc(h, &["I have normal, studded and hard types."])?;
                self.stage = 14;
            }
            14 | 31 | 105 => h.close()?,
            15 => {
                self.npc(
                    h,
                    &[
                        "Ah yes we have a new range of accessories in stock.",
                        "Essential items for an archer like you.",
                    ],
                )?;
                self.stage = 14;
            }
            20 => {
                self.npc(h, &["Indeed, cast your eyes on my wares, adventurer."])?;
                self.stage = 21;
            }
            21 => {
                h.close()?;
                self.shop(h)?;
            }
            30 => {
                self.npc(h, &["Very good, adventurer."])?;
                self.stage = 31;
            }
            100 => match button {
                1 => {
                    self.player(h, &[WHAT])?;
                    self.stage = 10;
                }
                2 => {
                    self.player(h, &[SELL])?;
                    self.stage = 20;
                }
                3 => {
                    self.player(h, &[CAPE])?;
                    self.stage = 101;
                }
                4 => {
                    self.player(h, &[ENOUGH])?;
                    self.stage = 30;
                }
                _ => {}
            },
            101 => {
                self.npc(h, &["Certainly! Right when you give me 99000 coins."])?;
                self.stage = 102;
            }
            102 => {
                self.options(h, &["Okay, here you go.", "No, thanks."])?;
                self.stage = 103;
            }
            103 => match button {
                1 => {
                    self.player(h, &["Okay, here you go."])?;
                    self.stage = 104;
                }
                2 => h.close()?,
                _ => {}
            },
            104 => {
                if h.purchase(RANGE)? {
                    self.npc(h, &["There you go! Enjoy."])?;
                }
                self.stage = 105;
            }
            _ => {}
        }
        Ok(())
    }

    /// `if (coins < cost) { "Oops..." } else { end(); pay; arrows }`.
    fn judge_pay<H: Host + ?Sized>(&mut self, h: &mut H, cost: i32, enter: bool) -> Result<()> {
        if h.amount(Held::Inventory, COINS)? < cost {
            self.player(h, &["Oops, I don't have enough coins on me..."])?;
            self.stage += 1;
        } else {
            h.close()?;
            h.dispatch_message("You pay the judge and he gives you 10 bronze arrows.")?;
            h.remove(Held::Inventory, COINS, cost)?;
            h.add(Held::Inventory, BRONZE_ARROW, 10)?;
            if enter {
                h.set_archery_targets(10)?;
                h.set_archery_total(0)?;
            }
        }
        Ok(())
    }

    fn judge<H: Host + ?Sized>(&mut self, h: &mut H, button: i32) -> Result<()> {
        match self.stage {
            999 => h.close()?,
            -1 => {
                if h.archery_targets()? > 0 {
                    self.npc(h, &["Hello again, do you need reminding of the rules?"])?;
                    self.stage = 20;
                } else if h.archery_total()? == 0 {
                    self.npc(h, &INVITE)?;
                    self.stage = 0;
                } else {
                    let reward = h.archery_total()? / 10;
                    self.judge_score(h, reward)?;
                    self.judge_reward(h, reward)?;
                    self.stage = 999;
                }
            }
            0 => {
                self.options(
                    h,
                    &[
                        "Sure, I'll give it a go.",
                        "What are the rules?",
                        "No thanks.",
                    ],
                )?;
                self.stage += 1;
            }
            1 => match button {
                1 => {
                    self.player(h, &["Sure, I'll give it a go."])?;
                    self.stage = 2;
                }
                2 => {
                    self.player(h, &["What are the rules?"])?;
                    self.stage = 5;
                }
                3 => {
                    self.player(h, &["No thanks."])?;
                    self.stage = 999;
                }
                _ => {}
            },
            2 => {
                self.npc(h, &["Great! That will be 200 coins then please."])?;
                self.stage += 1;
            }
            3 => self.judge_pay(h, 200, true)?,
            4 => {
                self.npc(h, &["Never mind, come back when you've got enough."])?;
                self.stage = 999;
            }
            5 | 22 => {
                self.npc(h, &["The rules are very simple:"])?;
                self.stage += 1;
            }
            6 | 23 => {
                self.npc(
                    h,
                    &[
                        "You're given 10 shots at the targets, for each hit",
                        "you will receive points. At the end you'll be",
                        "rewarded 1 ticket for every 10 points.",
                    ],
                )?;
                self.stage += 1;
            }
            7 => {
                self.npc(
                    h,
                    &[
                        "The tickets can be exchanged for goods from our stores.",
                        "Do you want to give it a go? Only 200 coins.",
                    ],
                )?;
                self.stage += 1;
            }
            8 => {
                self.options(h, &["Sure, I'll give it a go.", "No thanks."])?;
                self.stage += 1;
            }
            9 => match button {
                1 => {
                    self.player(h, &["Sure, I'll give it a go."])?;
                    self.stage = 2;
                }
                3 => {
                    self.player(h, &["No thanks."])?;
                    self.stage = 999;
                }
                _ => {}
            },
            20 => {
                let arrows = h.amount(Held::Inventory, BRONZE_ARROW)?
                    + h.amount(Held::Equipment, BRONZE_ARROW)?;
                if arrows < 1 {
                    self.player(
                        h,
                        &[
                            "Well, I actually don't have any more arrows. Could I",
                            "get some more?",
                        ],
                    )?;
                    self.stage = 25;
                } else {
                    self.options(
                        h,
                        &[
                            "Yes please.",
                            "No thanks, I've got it.",
                            "How am I doing so far?",
                        ],
                    )?;
                    self.stage += 1;
                }
            }
            21 => match button {
                1 => {
                    self.player(h, &["Yes please."])?;
                    self.stage += 1;
                }
                2 => {
                    self.player(h, &["No thanks, I've got it."])?;
                    self.stage = 30;
                }
                3 => {
                    self.player(h, &["How am I doing so far?"])?;
                    self.stage = 40;
                }
                _ => {}
            },
            24 => {
                self.npc(
                    h,
                    &[
                        "The tickets can be exchanged for goods from our stores.",
                        "Good Luck!",
                    ],
                )?;
                self.stage = 999;
            }
            25 => {
                self.npc(h, &["Ok, but it'll cost you 100 coins."])?;
                self.stage += 1;
            }
            26 => {
                self.options(h, &["Sure, I'll take some.", "No thanks."])?;
                self.stage += 1;
            }
            27 => match button {
                1 => {
                    self.player(h, &["Sure, I'll take some."])?;
                    self.stage += 1;
                }
                2 => {
                    self.player(h, &["No thanks."])?;
                    self.stage = 999;
                }
                _ => {}
            },
            28 => self.judge_pay(h, 100, false)?,
            30 => {
                self.npc(h, &["Glad to hear it, good luck!"])?;
                self.stage = 999;
            }
            40 => {
                let msg = if h.archery_total()? <= 0 {
                    "You haven't started yet."
                } else if h.archery_total()? <= 80 {
                    "Not bad, keep going."
                } else {
                    "You're pretty good, keep it up."
                };
                let first = format!("So far your score is: {}", h.archery_total()?);
                self.npc(h, &[&first, msg])?;
                self.stage = 999;
            }
            _ => {}
        }
        Ok(())
    }

    /// TowerAdvisor.handle: 999 ends and falls through into 0; stage 1 never
    /// moves on, so 2 and 3 are not reached.
    fn advisor<H: Host + ?Sized>(&mut self, h: &mut H) -> Result<()> {
        let stage = self.stage;
        if stage == 999 {
            h.close()?;
        }
        match stage {
            999 | 0 => {
                self.npc(h, &["Hi. We are in charge of this practice area."])?;
                self.stage += 1;
            }
            1 => self.player(h, &["This is a practice area?"])?,
            2 => {
                self.npc(
                    h,
                    &[
                        "Surrounding us are four towers. Each tower contains",
                        "trained archers of a different level. You'll notice",
                        "it's quite a distance, so you'll need a longbow.",
                    ],
                )?;
                self.stage += 1;
            }
            3 => {
                let level = h.level(RANGE)?;
                let lines: [&str; 3] = if level < 50 {
                    [
                        "As you're not very skilled, I advise you to practice",
                        "on the north tower. That'll provide the best",
                        "challenge for you.",
                    ]
                } else if level < 60 {
                    [
                        "You appear to be somewhat skilled with a bow, so I",
                        "advise you to practice on the south tower. That'll",
                        "provide the best challenge for you.",
                    ]
                } else if level < 70 {
                    [
                        "You appear to be fairly skilled with a bow, so I",
                        "advise you to practice on the south tower. That'll",
                        "provide the best challenge for you.",
                    ]
                } else {
                    [
                        "Looks like you're very skilled, so I advise you to",
                        "practice on the west tower. That'll provide the best",
                        "challenge for you.",
                    ]
                };
                self.npc(h, &lines)?;
                self.stage = 999;
            }
            _ => {}
        }
        Ok(())
    }
}

const INVITE: [&str; 3] = [
    "Hello there, would you like to take part in the",
    "archery competition? It only costs 200 coins to",
    "enter.",
];

/// `WarningInterface.handle(player, component, opcode, button, slot,
/// itemId)`: 17 climbs to the tower's top and the advisors in view shout,
/// 18 closes; always true.
pub fn warning_button<H: Host + ?Sized>(h: &mut H, button: i32) -> Result<bool> {
    match button {
        17 => {
            h.climb(TOWER_TOP)?;
            h.close_interface()?;
            let npcs = h.local_npcs(TOWER_TOP)?;
            let mut dir = "";
            for (n, id) in &npcs {
                if (684..=687).contains(id) {
                    dir = match id {
                        684 => "north",
                        685 => "east",
                        686 => "south",
                        687 => "west",
                        _ => dir,
                    };
                    h.npc_chat(n, &format!("The {dir} tower is occupied, get them!"))?;
                }
            }
        }
        18 => h.close_interface()?,
        _ => {}
    }
    Ok(true)
}

/// `ArcheryCompetitionPulse`: its delay (`Pulse(1, player, object)`) and
/// the target's location.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CompetitionPulse {
    pub delay: i32,
    pub target: [i32; 3],
}
impl CompetitionPulse {
    pub fn new(target: [i32; 3]) -> Self {
        Self { delay: 1, target }
    }

    /// `pulse()`: one shot, and the pulse always ends.
    pub fn pulse<H: Host + ?Sized>(&mut self, h: &mut H) -> Result<bool> {
        if h.archery_targets()? <= 0 {
            return Ok(true);
        }
        if self.delay == 1 {
            self.delay = h.attack_speed()?;
        }
        if !h.remove(Held::Equipment, BRONZE_ARROW, 1)? {
            return Ok(true);
        }
        h.fire_projectile(BRONZE_ARROW, self.target, 25)?;
        h.animate(426)?;
        h.lock(self.delay)?;

        let level = h.level(RANGE)?;
        let bonus = h.range_strength()?;
        let mut prayer = 1.0;
        prayer += h.prayer_bonus(RANGE)?;
        let mut cumulative = (f64::from(level) * prayer).floor();
        cumulative *= 1.0;
        let sum =
            14.0 + cumulative + f64::from(bonus / 8) + ((cumulative * f64::from(bonus)) * 0.016865);
        let mut hit = (sum as i32) / 10 + 1;
        let roll = h.random(3)?;
        hit = hit.wrapping_add(h.random_sign(roll)?);

        let target = 0.max(13 - hit);
        let (points, msg) = match target {
            0 => (100, "Bulls-Eye!"),
            1 => (50, "Hit Yellow!"),
            2..=4 => (30, "Hit Red!"),
            5..=8 => (20, "Hit Blue!"),
            9 | 10 => (10, "Hit Black!"),
            11..=13 => (0, "Missed!"),
            _ => (0, ""),
        };
        let xp = points / 2;

        h.add_experience(RANGE, f64::from(xp))?;
        let total = h.archery_total()?;
        h.set_archery_total(total + points)?;
        let targets = h.archery_targets()?;
        h.set_archery_targets(targets - 1)?;
        h.debug(&format!("Hit: {hit}"))?;
        let targets = h.archery_targets()?;
        h.debug(&format!("You have {targets} targets left."))?;
        let total = h.archery_total()?;
        h.debug(&format!("You have {total} score."))?;

        let points = h.archery_total()?;
        let left = h.archery_targets()?;
        h.open_component(SCORE)?;
        h.set_varp(156, 11 - left)?;
        h.set_varp(157, points)?;
        h.set_varp(158, target)?;
        h.send_string(msg, SCORE, 32)?;
        Ok(true)
    }
}
