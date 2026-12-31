//! `TraibornDialogue` (content/region/misthalin/varrock/quest/demonslayer/TraibornDialogue.java).
//! Wizard Traiborn (881), in the Wizards' Tower: his thingummywut ramblings
//! at any stage, and Demon Slayer's third key (stage 20: he needs 25 bones
//! for the ritual that opens his closet; with the bones his incantation
//! puts a closet (17434) up beside him for seven ticks, the bones go and
//! the key comes). Defined by DemonSlayer's `newInstance`.
//!
//! The original's quirks are kept: at stages other than 0 and 20 his
//! greeting leads nowhere (his `handle` has no branch for them), and at
//! stage 20 the thingummywut topics stop after their first line (the
//! stage-20 switch has no case for their stages).
//!
//! Checked against fixtures/traiborn-dialogue (oracle/traiborn-dialogue),
//! which compiles the class with the original DemonSlayer under the quest
//! kit's overlay; docs/demon-slayer.md has the scope.
use super::demon_slayer::{DEMON_SLAYER, THIRD_KEY, TRAIBORN};
use crate::world::{
    content::{
        self, Actor, Anim, Attr, Container,
        java_plugin::{self as j, lines},
        lumbridge::rune_mysteries::{QuestCall, quest_value},
        varrock::gertrude_dialogue::Host as Face,
        wiztower::wizard_mizgog_dialogue::Host as FaceLocation,
    },
    dialogue::{self as d, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`: Wizard Traiborn.
pub const TRAIBORN_NPC: i32 = 881;
/// `BONES`: 25 bones, or 25 of the other bones (2530).
pub const BONES: [(i32, i32); 2] = [(526, 25), (2530, 25)];
/// `ANIMATION` (536), and the incantation's `new Animation(4602)`.
pub const ANIMATION: i32 = 536;
pub const INCANTATION_ANIMATION: i32 = 4602;
/// The closet the incantation conjures: `new Scenery(17434,
/// Location.create(3113, 3161, 1), 11, 1)`.
pub const CLOSET: Closet = Closet {
    id: 17434,
    at: [3113, 3161, 1],
    kind: 11,
    rotation: 1,
};
/// The key's saved attribute: "/save:demon-slayer:traiborn".
pub const SAVE_TRAIBORN: &str = "/save:demon-slayer:traiborn";

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.varrock.quest.demonslayer.TraibornDialogue",
    topic: "traiborn-dialogue",
    live: true,
};
/// The scanned class whose `newInstance` registers [`PORT`]'s class.
pub const DEFINED_BY: &str = super::demon_slayer::CLASS;

/// A scenery object the dialogue builds: its id, location, type and
/// rotation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Closet {
    pub id: i32,
    pub at: [i32; 3],
    pub kind: i32,
    pub rotation: i32,
}

/// The `new Pulse(1)` of stage 386: its `counter`, the NPC and the player
/// it captured (the dialogue's fields) and the closet.
#[derive(Clone, PartialEq, Eq)]
pub struct ClosetPulse<N> {
    pub counter: i32,
    pub npc: Option<N>,
    pub player: Option<NodeHandle>,
    pub object: Closet,
}

/// The calls no shared service answers.
pub trait Host: content::Services {
    /// `SceneryBuilder.add(object)`.
    fn tb_scenery_add(&mut self, object: Closet) -> Result<()>;
    /// `SceneryBuilder.remove(object)` of the object `tb_scenery_add` put up.
    fn tb_scenery_remove(&mut self, object: Closet) -> Result<()>;
    /// `GameWorld.getPulser().submit(pulse)` of a `Pulse(1)` without
    /// nodes: [`closet_pulse`] each tick from the next until it answers
    /// true.
    fn tb_submit_pulse(&mut self, pulse: ClosetPulse<Self::Npc>) -> Result<()>;
}

/// `TraibornDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(TraibornDialogue)
}

fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}
fn quest<H: content::Host>(host: &mut H, p: &NodeHandle, call: QuestCall) -> Result<i32> {
    quest_value(host, p, DEMON_SLAYER, call)
}
/// `interpreter.sendDialogues(npc, HALF_GUILTY, ...)`.
fn half_npc<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    j::npc(host, this, Some(F::HalfGuilty), &lines(l))
}
/// `interpreter.sendDialogues(player, HALF_GUILTY, ...)`.
fn half_player<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    j::player(host, this, Some(F::HalfGuilty), &lines(l))
}
/// DialoguePlugin's `npc(messages...)`.
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.npc_lines(host, &lines(l))?;
    Ok(())
}
/// DialoguePlugin's `player(messages...)`.
fn say<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.player_lines(host, &lines(l))?;
    Ok(())
}
/// DialoguePlugin's `options(options...)`.
fn options<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.options(host, &lines(l))?;
    Ok(())
}
/// `container.containsItem(constant)` of a static Item constant.
fn holds<H: content::Host>(
    host: &mut H,
    p: &NodeHandle,
    c: Container,
    (id, amount): (i32, i32),
) -> Result<bool> {
    let item = content::lumbridge::tutors::Host::constant_item(host, id, amount)?;
    content::Services::container_contains_item(host, p, c, &item)
}
/// `getInventory().remove(constant)`.
fn remove<H: content::Host>(
    host: &mut H,
    p: &NodeHandle,
    (id, amount): (i32, i32),
) -> Result<bool> {
    let item = content::lumbridge::tutors::Host::constant_item(host, id, amount)?;
    content::Services::container_remove(host, p, Container::Inventory, &item)
}

/// The closet pulse's `pulse()`: `counter++`; at 5 Traiborn faces the
/// player, at 7 the closet goes and the pulse ends.
pub fn closet_pulse<H: content::Host>(
    host: &mut H,
    pulse: &mut ClosetPulse<H::Npc>,
) -> Result<bool> {
    let counter = pulse.counter;
    pulse.counter += 1;
    match counter {
        5 => {
            let n = pulse.npc.clone().ok_or(Error::Null)?;
            let p = pulse.player.clone().ok_or(Error::Null)?;
            Face::npc_face(host, &n, &p)?;
        }
        7 => {
            Host::tb_scenery_remove(host, pulse.object)?;
            return Ok(true);
        }
        _ => {}
    }
    Ok(false)
}

/// `TraibornDialogue`.
pub struct TraibornDialogue;

impl<H: content::Host> PluginBody<H> for TraibornDialogue {
    fn class_name(&self) -> &str {
        "TraibornDialogue"
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![TRAIBORN_NPC])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, TraibornDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        j::npc_arg(this, args)?;
        let p = player_of(this)?;
        quest(host, &p, QuestCall::Get)?;
        let bones = quest(host, &p, QuestCall::Stage)? == 20 && {
            let v = content::Services::attribute(host, &p, TRAIBORN)?;
            match v {
                None => false,
                Some(Attr::Bool(b)) => b,
                Some(_) => return Err(Error::Cast),
            }
        };
        if bones {
            npc(host, this, &["How are you doing finding bones?"])?;
            this.set_stage(380);
        } else {
            half_npc(host, this, &["Ello young thingummywut."])?;
            this.set_stage(0);
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let p = player_of(this)?;
        match quest(host, &p, QuestCall::Stage)? {
            20 => stage_20(host, this, &p, button)?,
            0 => handle_default(host, this, button)?,
            _ => {}
        }
        Ok(true)
    }
}

fn stage_20<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    p: &NodeHandle,
    button: i32,
) -> Result<()> {
    let to = |stage: i32| this.set_stage(stage);
    match this.stage() {
        0 => {
            let key = (THIRD_KEY, 1);
            if holds(host, p, Container::Inventory, key)? && holds(host, p, Container::Bank, key)? {
                options(
                    host,
                    this,
                    &[
                        "What's a thingummywut?",
                        "Teach me to be a mighty powerful wizard.",
                    ],
                )?;
            } else {
                let l = [
                    "What's a thingummywut?",
                    "Teach me to be a mighty powerful wizard.",
                    "I need to get a key given to you by Sir Prysin.",
                ];
                options(host, this, &l)?;
            }
            to(1);
        }
        1 => match button {
            1 | 2 => handle_default(host, this, button)?,
            3 => {
                say(
                    host,
                    this,
                    &["I need to get a key given to you by Sir Prysin."],
                )?;
                to(300);
            }
            _ => {}
        },
        300 => {
            npc(
                host,
                this,
                &["Sir Prysin? Who's that? What would I want his key", "for?"],
            )?;
            to(301);
        }
        301 => {
            say(
                host,
                this,
                &["Well, have you got any keys knocking around?"],
            )?;
            to(302);
        }
        302 => {
            let l = [
                "Now you come to mention it, yes I do have a key. It's",
                "in my special closet of valuable stuff. Now how do I get",
                "into that?",
            ];
            npc(host, this, &l)?;
            to(303);
        }
        303 => {
            let l = [
                "I sealed it using one of my magic rituals. So it would",
                "makes sense that another ritual would open it again.",
            ];
            npc(host, this, &l)?;
            to(304);
        }
        304 => {
            say(host, this, &["So do you know what ritual to use?"])?;
            to(305);
        }
        305 => {
            npc(host, this, &["Let me think a second."])?;
            to(306);
        }
        306 => {
            let l = [
                "Yes a simple drazier style ritual should suffice. Hmm,",
                "main problem with that is I'll need 25 sets of bones.",
                "Now where am I going to get hold of something like",
                "that?",
            ];
            npc(host, this, &l)?;
            to(307);
        }
        307 => {
            options(
                host,
                this,
                &[
                    "Hmm, that's too bad. I really need that key.",
                    "I'll get the bones for you.",
                ],
            )?;
            to(308);
        }
        308 => match button {
            1 => {
                say(
                    host,
                    this,
                    &["Hmm, that's too bad. I really need that key."],
                )?;
                to(330);
            }
            2 => {
                say(host, this, &["I'll get the bones for you."])?;
                to(340);
            }
            _ => {}
        },
        330 => {
            npc(host, this, &["Ah well, sorry I couldn't be any more help."])?;
            to(331);
        }
        331 | 389 | 381 => this.end(host)?,
        340 => {
            npc(host, this, &["Ooh that would be very good of you."])?;
            to(341);
        }
        341 => {
            say(
                host,
                this,
                &["Ok I'll speak to you when I've got some bones."],
            )?;
            to(342);
        }
        342 => {
            content::Services::put_attribute(host, p, SAVE_TRAIBORN, Attr::Bool(true))?;
            this.end(host)?;
        }
        380 => {
            if holds(host, p, Container::Inventory, BONES[0])?
                || holds(host, p, Container::Inventory, BONES[1])?
            {
                say(host, this, &["I have some bones."])?;
                to(382);
            } else {
                say(host, this, &["I don't have all the bones yet."])?;
                to(381);
            }
        }
        382 => {
            npc(host, this, &["Give 'em here then."])?;
            to(383);
        }
        383 => {
            let l = lines(&["You give Traiborn 25 sets of bones."]);
            this.send_dialogue(host, Some(&l))?;
            to(384);
        }
        384 => {
            npc(host, this, &["Hurrah! That's all 25 sets of bones."])?;
            to(385);
        }
        385 => {
            let n = this.npc().ok_or(Error::Null)?;
            content::Services::animate(host, Actor::Npc(&n), Anim::new(INCANTATION_ANIMATION))?;
            let l = [
                "Wings of dark and colour too,",
                "Spreading in the morning dew;",
                "Locked away I have a key;",
                "Return it now, please, unto me.",
            ];
            npc(host, this, &l)?;
            to(386);
        }
        386 => {
            Host::tb_scenery_add(host, CLOSET)?;
            let n = this.npc().ok_or(Error::Null)?;
            FaceLocation::mz_npc_face_location(host, &n, CLOSET.at)?;
            content::Services::animate(host, Actor::Npc(&n), Anim::new(ANIMATION))?;
            if !holds(host, p, Container::Inventory, BONES[0])?
                && !holds(host, p, Container::Inventory, BONES[1])?
            {
                this.end(host)?;
                return Ok(());
            }
            if remove(host, p, BONES[0])? || remove(host, p, BONES[1])? {
                content::Services::remove_attribute_key(host, p, TRAIBORN)?;
                let key = content::lumbridge::tutors::Host::constant_item(host, THIRD_KEY, 1)?;
                content::Services::container_add(host, p, Container::Inventory, &key)?;
                j::item(host, this, THIRD_KEY, "Traiborn hands you a key.")?;
                to(387);
            }
            let pulse = ClosetPulse {
                counter: 0,
                npc: this.npc(),
                player: this.player(),
                object: CLOSET,
            };
            Host::tb_submit_pulse(host, pulse)?;
        }
        387 => {
            say(host, this, &["Thank you very much."])?;
            to(388);
        }
        388 => {
            npc(
                host,
                this,
                &["Not a problem for a friend of Sir What's-his-face."],
            )?;
            to(389);
        }
        _ => {}
    }
    Ok(())
}

/// `handleDefault(buttonId)`: the thingummywut and the wizard.
fn handle_default<H: content::Host>(host: &mut H, this: &Plugin<H>, button: i32) -> Result<()> {
    let to = |stage: i32| this.set_stage(stage);
    match this.stage() {
        0 => {
            let l = [
                "What's a thingummywut?",
                "Teach me to be a mighty and powerful wizard.",
            ];
            j::options(host, this, "Select an Option", &l)?;
            to(1);
        }
        1 => match button {
            1 => {
                half_player(host, this, &["What's a thingummywut?"])?;
                to(10);
            }
            2 => {
                half_player(
                    host,
                    this,
                    &["Teach  me to be a mighty and powerful wizard."],
                )?;
                to(20);
            }
            _ => {}
        },
        10 => {
            half_npc(host, this, &["A thingummywut? Where? Where?"])?;
            to(11);
        }
        11 => {
            let l = [
                "Those pesky thingummywuts. They get everywhere.",
                "They leave a terrible mess too.",
            ];
            half_npc(host, this, &l)?;
            to(12);
        }
        12 => {
            let l = [
                "Err you just called me a thingummywut.",
                "Tell me what they look like and I'll mask 'em.",
            ];
            j::options(host, this, "Select an Option", &l)?;
            to(13);
        }
        13 => match button {
            1 => {
                half_player(host, this, &["Err you just called me thingummywut."])?;
                to(100);
            }
            2 => {
                half_player(
                    host,
                    this,
                    &["Tell me what they look like and I'll mash 'em."],
                )?;
                to(120);
            }
            _ => {}
        },
        120 => {
            half_npc(
                host,
                this,
                &["Don't be ridiculous. No-one has ever seen one."],
            )?;
            to(121);
        }
        121 => {
            let l = [
                "They're invisible, or a myth, or a figment of my",
                "imagination. Can't remember which right now.",
            ];
            half_npc(host, this, &l)?;
            to(122);
        }
        122 | 131 | 111 | 61 | 41 => this.end(host)?,
        100 => {
            let l = [
                "You're a thingummywut? I've never seen one up close",
                "before. They said I was mad!",
            ];
            half_npc(host, this, &l)?;
            to(101);
        }
        101 => {
            let l = [
                "Now you are my proof! There ARE thingummywuts in",
                "this tower. Now where can I find a cage big enough to",
                "keep you?",
            ];
            half_npc(host, this, &l)?;
            to(102);
        }
        102 => {
            let l = [
                "Err I'd better be off really.",
                "They're right, you are mad.",
            ];
            j::options(host, this, "Select an Option", &l)?;
            to(103);
        }
        103 => match button {
            1 => {
                half_player(host, this, &["Err I'd better be off really."])?;
                to(110);
            }
            2 => {
                half_player(host, this, &["They're right, you are mad."])?;
                to(130);
            }
            _ => {}
        },
        130 => {
            let l = ["That's a pity. I thought maybe they were winding me", "up."];
            half_npc(host, this, &l)?;
            to(131);
        }
        110 => {
            let l = [
                "Oh ok, have a good time, and watch out for sheep!",
                "They're more cunning than they look.",
            ];
            half_npc(host, this, &l)?;
            to(111);
        }
        20 => {
            let l = [
                "Wizard eh? You don't want any truck with that sort.",
                "They're not to be trusted. That's what I've heard",
                "anyways.",
            ];
            half_npc(host, this, &l)?;
            to(21);
        }
        21 => {
            let l = [
                "So aren't you a wizard?",
                "Oh I'd better stop talking to you then.",
            ];
            j::options(host, this, "Select an Option", &l)?;
            to(22);
        }
        22 => match button {
            1 => {
                half_player(host, this, &["So aren't you a wizard?"])?;
                to(40);
            }
            2 => {
                half_player(host, this, &["Oh I'd better stop talking to you then."])?;
                to(60);
            }
            _ => {}
        },
        60 => {
            half_npc(host, this, &["Cheerio then. It was nice chatting to you."])?;
            to(61);
        }
        40 => {
            let l = [
                "How dare you? Of course I'm a wizard. Now don't be",
                "so cheeky or I'll turn you into a frog.",
            ];
            half_npc(host, this, &l)?;
            to(41);
        }
        _ => {}
    }
    Ok(())
}
