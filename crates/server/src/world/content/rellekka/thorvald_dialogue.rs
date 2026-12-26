//! `ThorvaldDialogue` (content/region/fremennik/rellekka/quest/thefremenniktrials/ThorvaldDialogue.kt). Thorvald
//! the Warrior (1289), a councillor of The Fremennik Trials: his trial (Koschei below his house,
//! `fremtrials:warrior-accepted`; the vote is set by the fight, `fremtrials:thorvald-vote`), the words after the
//! fight (opened with a second argument), and his link of Sigmund's trade chain (the warrior's contract 3710 for
//! Manni's champion's token 3706).
//!
//! Checked against fixtures/thorvald-dialogue (oracle/thorvald-dialogue compiles it unchanged under the quest
//! kit's overlay; docs/fremennik-trials.md). He never sets the plugin's `npc`, so his first id speaks.
use super::trials::{self as t, Say::*, npcl, options, player_of, playerl};
use crate::world::{
    content,
    dialogue::{Arg, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`: `NPCs.THORVALD_THE_WARRIOR_1289`.
pub const THORVALD: i32 = 1289;
/// The champion's token and the warrior's contract.
pub const TOKEN: i32 = 3706;
pub const CONTRACT: i32 = 3710;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.fremennik.rellekka.quest.thefremenniktrials.ThorvaldDialogue",
    topic: "thorvald-dialogue",
    live: true,
};

/// `ThorvaldDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(ThorvaldDialogue)
}

/// `ThorvaldDialogue`: no state of its own.
pub struct ThorvaldDialogue;

/// The stages that only say a line and move on, in the original's order.
const SCRIPT: &[(i32, t::Say, i32)] = &[
    (
        0,
        Nl(
            F::Friendly,
            "And greetings to you too. It is good to see new blood entering the Fremennik; we gain our strength by bringing new warriors into the tribe.",
        ),
        1000,
    ),
    (
        60,
        Nl(
            F::Neutral,
            "Hello yourself, outerlander. What brings you to dare speak to a mighty Fremennik warrior such as myself?",
        ),
        61,
    ),
    (
        61,
        Pl(F::HalfAsking, "Erm... are you a member of the council?"),
        62,
    ),
    (
        62,
        Nl(
            F::Neutral,
            "The Fremennik council of elders? Why, of course I am. I am recognised as one the clans mightiest warriors.",
        ),
        63,
    ),
    (63, Nl(F::HalfAsking, "What is it to you outerlander?"), 64),
    (
        64,
        Pl(
            F::Neutral,
            "Well... I was wondering if you could vote for me to become a Fremennik.",
        ),
        65,
    ),
    (
        65,
        Nl(
            F::Laugh,
            "An outerlander wishes to become a Fremennik!?!? Ha! That is priceless!",
        ),
        66,
    ),
    (
        66,
        Nl(
            F::Neutral,
            "Well, let us say that I am not totally against this concept. As a warrior, I appreciate the value of brave and powerful warriors to our clan, and even though you may be an outerlander,",
        ),
        67,
    ),
    (
        67,
        Nl(
            F::Neutral,
            "I will not hold this against you if you can prove yourself to be fierce of heart in a combat situation to me.",
        ),
        68,
    ),
    (
        68,
        Pl(
            F::Neutral,
            "So how can I prove that? You want to fight me? Come on then, bring it on! Right here, right now, buddy!",
        ),
        69,
    ),
    (
        69,
        Nl(
            F::LoudlyLaughing,
            "Hahahahaha! You certainly show some spirit for an outerlander!",
        ),
        70,
    ),
    (
        70,
        Nl(
            F::Neutral,
            "But spirit does not always make a good warrior. It takes both skill and spirit to be so. I have a test that I give all Fremenniks on their path to be a member of the clan.",
        ),
        71,
    ),
    (
        71,
        Nl(
            F::Neutral,
            "My test will challenge both your combat prowess and your bravery equally. Should you pass it you will earn my vote at the council, and more importantly my respect for you as a warrior.",
        ),
        72,
    ),
    (
        72,
        Nl(
            F::HalfAsking,
            "So what say you, outerlander? Are you prepared for the battle?",
        ),
        73,
    ),
    (
        80,
        Nl(
            F::Laugh,
            "Hahahahaha! I'm beginning to like you already, outerlander!",
        ),
        81,
    ),
    (
        81,
        Nl(
            F::Neutral,
            "Then allow me to present you with my challenge; This ladder here will take you to a place of combat. I have placed a special warrior down there to challenge you.",
        ),
        82,
    ),
    (
        82,
        Nl(
            F::Neutral,
            "Battle him to the death, and you will pass my challenge. If at any point you wish to leave combat, simply climb back up the ladder, to leave that place. If you leave you will of course fail the test.",
        ),
        83,
    ),
    (
        83,
        Nl(
            F::Neutral,
            "You may retry my test in the future if you fail, but you must stay down there until the death if you wish for my vote at the council. You must defeat him three times to prove that you are worthy.",
        ),
        84,
    ),
    (
        84,
        Nl(
            F::Neutral,
            "The fourth time that you fight him will be to the death, so do not show cowardice.",
        ),
        85,
    ),
    (85, Pl(F::EvilLaugh, "Is that all? It will be easy!"), 86),
    (
        86,
        Nl(
            F::Neutral,
            "No, there is one more important rule; You may not enter the battleground with any armour or weaponry of any kind.",
        ),
        87,
    ),
    (
        87,
        Nl(
            F::Neutral,
            "If you need to place your equipment into your bank account, I recommend that you speak to the seer, who knows a spell that will do that for you.",
        ),
        1000,
    ),
    (
        90,
        Nl(
            F::Neutral,
            "Hmm, not so brave after all, outerlander? Perhaps it is for the best. I doubt you have what it takes to pass my challenge.",
        ),
        1000,
    ),
    (
        110,
        Nl(
            F::Neutral,
            "I will not offer my vote to anybody whose bravery in combat I do not trust completely. You must go down that ladder and fight your foe to the death.",
        ),
        1000,
    ),
    (
        120,
        Nl(
            F::Neutral,
            "Ah, a wise question before entering combat. His name is Koschei the deathless. He is something of a mystery, even to us.",
        ),
        121,
    ),
    (
        121,
        Nl(
            F::Neutral,
            "On one of our regular raiding parties, our longship discovered a man in the frozen waters far north-east of here. We took him aboard our ship, thinking he must be dead.",
        ),
        122,
    ),
    (
        122,
        Nl(
            F::Neutral,
            "To our amazement he was perfectly healthy, even though he must have been in those deadly icey waters for many weeks.",
        ),
        123,
    ),
    (
        123,
        Nl(
            F::Neutral,
            "He has no memory of who he is, or how he came to be there, except for his own name: Koschei. We named him 'The Deathless' because he is seemingly unkillable!",
        ),
        124,
    ),
    (
        124,
        Nl(
            F::Neutral,
            "Any combat technique used against him, he learns instantly! He also apparently can heal himself from any wound at will!",
        ),
        125,
    ),
    (
        125,
        Nl(
            F::Neutral,
            "When he attacks, his weapon moves like a whirlwind! He can hide his combat level from his opponents at will as well!",
        ),
        126,
    ),
    (
        126,
        Nl(
            F::Neutral,
            "He is truly a horribly fierce opponent to face! I am only glad that he has chosen to stay here with us!",
        ),
        127,
    ),
    (
        127,
        Nl(
            F::Neutral,
            "The daylight makes him feel weak, so we have built him his own battleground beneath this building, where he can train his fiercesome skills without being disturbed.",
        ),
        128,
    ),
    (
        128,
        Pl(F::Laugh, "But he can't REALLY be unkillable..."),
        129,
    ),
    (129, Pl(F::Suspicious, "...can he?"), 130),
    (
        130,
        Nl(
            F::Neutral,
            "Some say he cannot die, for he has hidden his heart outside of his body to be kept forever safe in a duck egg.",
        ),
        131,
    ),
    (
        131,
        Nl(
            F::Neutral,
            "Others say he has been cursed by the gods to wander this land forever, never knowing any peace in his life, but only combat.",
        ),
        132,
    ),
    (
        132,
        Nl(
            F::Neutral,
            "Some claim that the sword he carries is the source of all his power, and if he should lose it, then exactly one minute later, he will turn back into his true form; A weakened, lame, old man.",
        ),
        133,
    ),
    (133, Pl(F::HalfAsking, "And what do you believe?"), 134),
    (
        134,
        Nl(
            F::Neutral,
            "I believe you shouldn't look a gift horse in the mouth. He is a fearfully powerful warrior, but more importantly; He is on OUR side, not against us.",
        ),
        135,
    ),
    (
        135,
        Nl(
            F::Neutral,
            "He is content testing the battle skills of anyone taking their Fremennik trials of manhood, and I am content knowing that should an enemy ever invade",
        ),
        136,
    ),
    (
        136,
        Nl(
            F::Neutral,
            "our town, while our warriors are out on a raiding party, Koschei will be able to hold off ANY invader long enough for us to make our return.",
        ),
        1000,
    ),
    (
        140,
        Nl(
            F::Friendly,
            "Yes of course outerlander! If you bring me five raw sardines then I will vote for you instead!",
        ),
        141,
    ),
    (141, Pl(F::ExtremelyShocked, "REALLY?!?!?"), 142),
    (
        142,
        Nl(
            F::LoudlyLaughing,
            "HAHAHAHAHAHA! No, of course not! You are stupid, even by outerlander standards!",
        ),
        143,
    ),
    (
        143,
        Nl(
            F::Neutral,
            "If you want my vote, you must pass my trial. It is as simple as that.",
        ),
        1000,
    ),
    (
        150,
        Pl(
            F::Neutral,
            "But... I don't understand... I did not manage to beat Koschei...",
        ),
        151,
    ),
    (
        151,
        Nl(
            F::Neutral,
            "I did not say you had to, outerlander! All I asked was that you fought to the death! And you did! The death was your own!",
        ),
        152,
    ),
    (
        152,
        Nl(
            F::Neutral,
            "I was not interested in how strong you are! I was interested in how BRAVE you are!",
        ),
        153,
    ),
    (
        153,
        Nl(
            F::Neutral,
            "You fought a superior enemy to your very last breath - THAT is bravery.",
        ),
        154,
    ),
    (
        154,
        Nl(
            F::Neutral,
            "I would be honoured to represent you to the council as worthy of being a Fremennik after watching that superb battle!",
        ),
        1000,
    ),
    (
        160,
        Nl(
            F::Neutral,
            "Absolutely! I watched the entire battle, and was extremely impressed with your bravery in combat!",
        ),
        1000,
    ),
    (
        200,
        Nl(
            F::Annoyed,
            "Know you not who I am outerlander? There are none more brave or powerful than me amongst all the Fremennik!",
        ),
        201,
    ),
    (
        201,
        Nl(
            F::Angry,
            "The role of bodyguard is below me, as a noble warrior. You might as well ask me to babysit the children!",
        ),
        202,
    ),
    (
        202,
        Pl(F::Thinking, "Is there no way you would do this for me?"),
        203,
    ),
    (
        203,
        Nl(
            F::Annoyed,
            "There is but one way outerlander. Since I was steeled in battle, I have dreamt of earning my place at the Champions Table in the Long Hall.",
        ),
        204,
    ),
    (
        204,
        Nl(
            F::Annoyed,
            "It is a tradition amongst us that the bravest and strongest are honoured with a table of champions to drink and feast all that they can in our Long Hall.",
        ),
        205,
    ),
    (
        205,
        Nl(
            F::Annoyed,
            "Unfortunately, there are only a fixed number of places available at the table, and these places were all filled many moons ago by others.",
        ),
        206,
    ),
    (
        206,
        Nl(
            F::Annoyed,
            "Although my worthiness is undeniable, the only way I may take my place is if one of those already there die, or give up their place to me voluntarily.",
        ),
        207,
    ),
    (
        207,
        Pl(
            F::Thinking,
            "So you want me to go kill one of them off for you? Make it look like an accident?",
        ),
        208,
    ),
    (
        208,
        Nl(
            F::ExtremelyShocked,
            "WHAT? No, no, not at all! I am shocked you would suggest such a thing!",
        ),
        209,
    ),
    (
        209,
        Nl(
            F::Thinking,
            "If you can persuade one of the Revellers to give up their Champions' Token to you so that I might take their place, you may have my contract as a bodyguard.",
        ),
        210,
    ),
    (
        211,
        Nl(
            F::Happy,
            "You will need to persuade one of the revellers in the Long Hall to give up their token, and their place, in deference to my own worthiness somehow.",
        ),
        1000,
    ),
    (214, Nl(F::Annoyed, "I'm afraid not, outerlander."), 1000),
    (
        215,
        Nl(
            F::Angry,
            "Oh you would, would you outerlander? I have already told you, I will not demean myself with such a baby sitting job until I can sit in the Longhall with pride.",
        ),
        216,
    ),
    (
        216,
        Pl(
            F::Happy,
            "It's a good thing I have the Champions' Token right here then, isn't it?",
        ),
        217,
    ),
    (
        217,
        Nl(
            F::Happy,
            "Ah... well this is a different matter. With that token I can claim my rightful place as a champion in the Long hall!",
        ),
        218,
    ),
    (
        219,
        Nl(
            F::Happy,
            "Here outerlander, take this contract; I will fulfill it to my utmost.",
        ),
        1000,
    ),
    (
        220,
        Nl(
            F::Happy,
            "You misunderstand, outerlander. Normally I will only battle for a noble cause, but have never been recognised as a true champion here.",
        ),
        221,
    ),
    (
        221,
        Nl(
            F::Happy,
            "With this Champion's token, I can stand alongside my warrior brethren in the Long Hall, and revel in the glories of past victories together!",
        ),
        1000,
    ),
    (
        250,
        Nl(
            F::Happy,
            "And greetings to you too. It is good to see new blood entering the Fremennik; we gain our strength by bringing new warriors into the tribe.",
        ),
        1000,
    ),
];

impl<H: content::Host> PluginBody<H> for ThorvaldDialogue {
    fn class_name(&self) -> &str {
        "ThorvaldDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![THORVALD])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, ThorvaldDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        let p = player_of(this)?;
        if t::holds(host, &p, TOKEN)? {
            let l = "I would like your contract to offer your services as a bodyguard.";
            playerl(host, this, F::Happy, l)?;
            this.set_stage(215);
        } else if t::holds(host, &p, CONTRACT)? {
            let l = "You didn't take much persuading to 'lower' yourself to a bodyguard.";
            playerl(host, this, F::Asking, l)?;
            this.set_stage(220);
        } else if t::attr_true(host, &p, "sigmundreturning")? {
            playerl(host, this, F::Asking, "Is this item for you?")?;
            this.set_stage(214);
        } else if t::attr_is(host, &p, "sigmund-steps", 11)? {
            let l = "I don't suppose you have any idea where I could find the token to allow your seat at the champions table?";
            playerl(host, this, F::Asking, l)?;
            this.set_stage(211);
        } else if t::attr_is(host, &p, "sigmund-steps", 10)? {
            let l = "I don't suppose you have any idea where I could find a brave and powerful warrior to act as a bodyguard?";
            playerl(host, this, F::Asking, l)?;
            this.set_stage(200);
        } else if args.len() > 1 {
            let l = "Hahaha! Well fought outerlander! Now come down from there, you have passed my trial with flying colours!";
            npcl(host, this, F::Friendly, l)?;
            this.set_stage(150);
        } else if t::complete(host, &p)? {
            playerl(host, this, F::Friendly, "Howdy Thorvald!")?;
            this.set_stage(0);
        } else if t::api_stage(host, &p)? > 0 && t::attr_bool(host, &p, "fremtrials:thorvald-vote")?
        {
            let l = "So can I count on your vote at the council of elders now Thorvald?";
            playerl(host, this, F::Friendly, l)?;
            this.set_stage(160);
        } else if t::complete(host, &p)? {
            playerl(host, this, F::Happy, "Howdy Thorvald!")?;
            this.set_stage(250);
        } else if t::api_stage(host, &p)? == 0 {
            let l = "Leave me be, outerlander. I have nothing to say to the likes of you.";
            npcl(host, this, F::Annoyed, l)?;
            this.set_stage(1000);
        } else if t::api_stage(host, &p)? > 0
            && !t::attr_bool(host, &p, "fremtrials:thorvald-vote")?
        {
            if t::attr_bool(host, &p, "fremtrials:warrior-accepted")? {
                options(
                    host,
                    this,
                    &[
                        "What do I have to do again?",
                        "Who is my opponent?",
                        "Can't I do something else?",
                    ],
                )?;
                this.set_stage(100);
            } else {
                playerl(host, this, F::Friendly, "Hello!")?;
                this.set_stage(60);
            }
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let stage = this.stage();
        match stage {
            73 => {
                options(host, this, &["Yes", "No"])?;
                this.set_stage(74);
            }
            74 => match button {
                1 => {
                    let l = "Am I prepared? I'll show you what combat's all about, you big sissy barbarian type guy!";
                    playerl(host, this, F::EvilLaugh, l)?;
                    let p = player_of(this)?;
                    t::set_true(host, &p, "/save:fremtrials:warrior-accepted")?;
                    this.set_stage(80);
                }
                2 => {
                    let l =
                        "No thanks, I'm pretty sure that I can find someone else to vote for me.";
                    playerl(host, this, F::Neutral, l)?;
                    this.set_stage(90);
                }
                _ => {}
            },
            100 => match button {
                1 => {
                    let l = "So what do I have to do to earn your vote at the council again?";
                    playerl(host, this, F::HalfAsking, l)?;
                    this.set_stage(110);
                }
                2 => {
                    playerl(host, this, F::HalfAsking, "So, who is my opponent?")?;
                    this.set_stage(120);
                }
                3 => {
                    // The original goes on at 130, the middle of the opponent's story, not 140.
                    let l = "I don't really like fighting that much... Isn't there something else I can do to earn your vote at the council of elders?";
                    playerl(host, this, F::HalfAsking, l)?;
                    this.set_stage(130);
                }
                _ => {}
            },
            210 => {
                playerl(host, this, F::Happy, "Okay, I'll see what I can do.")?;
                let p = player_of(this)?;
                t::increment(host, &p, "sigmund-steps")?;
                this.set_stage(1000);
            }
            218 => {
                let l = "Here outerlander, I can suffer the indignity of playing babysitter if it means that I can then revel with my warrior equals in the Long Hall afterwards!";
                npcl(host, this, F::Happy, l)?;
                let p = player_of(this)?;
                if t::api_remove(host, &p, TOKEN)? {
                    t::api_add(host, &p, CONTRACT)?;
                    this.set_stage(219);
                }
            }
            1000 => this.end(host)?,
            _ => {
                t::script(host, this, stage, SCRIPT)?;
            }
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
