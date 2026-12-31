//! `SirPyrsinDialogue` (content/region/misthalin/varrock/quest/demonslayer/SirPyrsinDialogue.java).
//! Sir Prysin (883; 4657 while he holds the open box), in Varrock Palace:
//! Demon Slayer's middle. At stage 10 Gypsy Aris's name gets the story of
//! Silverlight's three keys and "key hunting" sets stage 20; at stage 20 the
//! three keys open the box (a 13-tick pulse: the player and Prysin placed,
//! his animations and transforms, the keys taken, Silverlight given, stage
//! 30) and the castle drain's search (DemonSlayerPlugin's `open(883, 883,
//! "key")`) has the player wonder about the key; at stage 30 a lost
//! Silverlight is given back; after the quest he sells another for 500 coins.
//! Defined by DemonSlayer's `newInstance`.
//!
//! Checked against fixtures/sir-prysin-dialogue
//! (oracle/sir-prysin-dialogue, with DemonSlayerPlugin and
//! DSlayerDrainPlugin: [`super::demon_slayer_plugin`]), which compiles the
//! classes with the original DemonSlayer under the quest kit's overlay;
//! docs/demon-slayer.md has the scope.
use super::demon_slayer::{DEMON_SLAYER, FIRST_KEY, SECOND_KEY, SILVERLIGHT, THIRD_KEY};
use crate::world::{
    content::{
        self, Actor, Anim, ApiContainer, Attr, Container, ItemArg,
        burthorpe::files::send_item_dialogue,
        java_plugin::{self as j, lines},
        lumbridge::rune_mysteries::{QuestCall, quest_value},
        pisc::mathias_flaconry_dialogue::Host as Removal,
        wiztower::wizard_mizgog_dialogue::Host as FaceLocation,
    },
    dialogue::{self as d, END_DIALOGUE, Error, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`: Sir Prysin and the Sir Prysin holding the box.
pub const IDS: [i32; 2] = [883, 4657];
pub const PRYSIN: i32 = 883;
pub const PRYSIN_BOX: i32 = 4657;
/// Where the pulse puts the player and Prysin, and where he faces.
pub const PLAYER_AT: [i32; 3] = [3204, 3470, 0];
pub const PRYSIN_AT: [i32; 3] = [3204, 3469, 0];
pub const PRYSIN_FACES: [i32; 3] = [3204, 3468, 0];
/// The box's varp value (222) and the saved attribute the pulse sets.
pub const VARP: i32 = 222;
pub const RECEIVED_VALUE: i32 = 5653570;
pub const RECEIVED: &str = "/save:demon-slayer:received";
/// The coins and the price of another Silverlight.
pub const COINS: i32 = 995;
pub const PRICE: i32 = 500;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.varrock.quest.demonslayer.SirPyrsinDialogue",
    topic: "sir-prysin-dialogue",
    live: true,
};
/// The scanned class whose `newInstance` registers [`PORT`]'s class.
pub const DEFINED_BY: &str = super::demon_slayer::CLASS;

/// The `new Pulse(1, player)` of stage 301: its `counter` and the dialogue
/// whose fields (`npc`, `quest`, `interpreter`, `stage`) it reads.
pub struct SilverlightPulse<H: content::Host> {
    pub counter: i32,
    pub plugin: Plugin<H>,
}
impl<H: content::Host> Clone for SilverlightPulse<H> {
    fn clone(&self) -> Self {
        Self {
            counter: self.counter,
            plugin: self.plugin.clone(),
        }
    }
}

/// The calls no shared service answers.
pub trait Host: content::Services {
    /// `entity.getProperties().setTeleportLocation(Location.create(at))`.
    fn sp_teleport(&mut self, entity: Actor<'_, Self::Npc>, at: [i32; 3]) -> Result<()>;
    /// `npc.getLocation()`.
    fn sp_npc_location(&mut self, npc: &Self::Npc) -> Result<[i32; 3]>;
    /// `player.getLocation()`.
    fn sp_player_location(&mut self, player: &NodeHandle) -> Result<[i32; 3]>;
    /// `entity.lock()` (for good) and `entity.unlock()`.
    fn sp_lock(&mut self, entity: Actor<'_, Self::Npc>) -> Result<()>;
    fn sp_unlock(&mut self, entity: Actor<'_, Self::Npc>) -> Result<()>;
    /// `npc.getWalkingQueue().reset()`.
    fn sp_npc_walk_reset(&mut self, npc: &Self::Npc) -> Result<()>;
    /// `npc.getPulseManager().clear()`.
    fn sp_npc_pulse_clear(&mut self, npc: &Self::Npc) -> Result<()>;
    /// `player.face(npc)`.
    fn sp_player_face(&mut self, player: &NodeHandle, npc: &Self::Npc) -> Result<()>;
    /// `npc.transform(id)`.
    fn sp_npc_transform(&mut self, npc: &Self::Npc, id: i32) -> Result<()>;
    /// `GameWorld.getPulser().submit(new Pulse(1, player) {...})`:
    /// [`silverlight_pulse`] each tick from the next until it answers true
    /// (it stops when the player leaves).
    fn sp_submit_pulse(&mut self, player: &NodeHandle, pulse: SilverlightPulse<Self>) -> Result<()>
    where
        Self: content::Host;
}

/// `SirPyrsinDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(SirPyrsinDialogue::default())
}

fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}
fn body<H: content::Host>(this: &Plugin<H>) -> Result<&SirPyrsinDialogue> {
    this.body::<SirPyrsinDialogue>().ok_or(Error::Cast)
}
fn quest<H: content::Host>(host: &mut H, p: &NodeHandle, call: QuestCall) -> Result<i32> {
    quest_value(host, p, DEMON_SLAYER, call)
}
/// DialoguePlugin's `npc(id, messages...)` with the plugin's `id` field.
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    let id = body(this)?.id.load(std::sync::atomic::Ordering::Relaxed);
    this.npc_id(host, id, &lines(l))?;
    Ok(())
}
/// DialoguePlugin's `npc(messages...)`: the `npc` field's id.
fn npc_plain<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.npc_lines(host, &lines(l))?;
    Ok(())
}
fn say<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.player_lines(host, &lines(l))?;
    Ok(())
}
fn options<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.options(host, &lines(l))?;
    Ok(())
}
/// `container.containsItem(constant)` of a DemonSlayer Item constant.
fn holds<H: content::Host>(host: &mut H, p: &NodeHandle, c: Container, id: i32) -> Result<bool> {
    let item = content::lumbridge::tutors::Host::constant_item(host, id, 1)?;
    content::Services::container_contains_item(host, p, c, &item)
}
fn add_constant<H: content::Host>(host: &mut H, p: &NodeHandle, id: i32) -> Result<bool> {
    let item = content::lumbridge::tutors::Host::constant_item(host, id, 1)?;
    content::Services::container_add(host, p, Container::Inventory, &item)
}

/// The box pulse's `pulse()`: `counter++`, then the step of the old value;
/// true at 13.
pub fn silverlight_pulse<H: content::Host>(
    host: &mut H,
    pulse: &mut SilverlightPulse<H>,
) -> Result<bool> {
    let this = pulse.plugin.clone();
    let p = player_of(&this)?;
    let counter = pulse.counter;
    pulse.counter += 1;
    let npc = || this.npc().ok_or(Error::Null);
    match counter {
        1 => {
            Host::sp_teleport(host, Actor::Player(&p), PLAYER_AT)?;
            let n = npc()?;
            if Host::sp_npc_location(host, &n)? != PRYSIN_AT {
                Host::sp_teleport(host, Actor::Npc(&n), PRYSIN_AT)?;
            }
            Host::sp_lock(host, Actor::Npc(&n))?;
            Host::sp_npc_walk_reset(host, &n)?;
            Host::sp_npc_pulse_clear(host, &n)?;
            FaceLocation::mz_npc_face_location(host, &n, PRYSIN_FACES)?;
            Host::sp_player_face(host, &p, &n)?;
        }
        2 => {
            content::Services::animate(host, Actor::Npc(&npc()?), Anim::new(4597))?;
        }
        9 => {
            content::Services::set_varp(host, &p, VARP, RECEIVED_VALUE, true)?;
            content::Services::put_attribute(host, &p, RECEIVED, Attr::Bool(true))?;
            content::Services::animate(host, Actor::Npc(&npc()?), Anim::new(4607))?;
        }
        10 => Host::sp_npc_transform(host, &npc()?, PRYSIN_BOX)?,
        11 => {
            let at = Host::sp_player_location(host, &p)?;
            FaceLocation::mz_npc_face_location(host, &npc()?, at)?;
        }
        12 => {
            let n = npc()?;
            Host::sp_npc_transform(host, &n, PRYSIN)?;
            // remove(FIRST_KEY, SECOND_KEY, THIRD_KEY): the original body of
            // remove(Item...) over the constants.
            let mut removed = true;
            for id in [FIRST_KEY, SECOND_KEY, THIRD_KEY] {
                let item = content::lumbridge::tutors::Host::constant_item(host, id, 1)?;
                if !Removal::container_remove_fire(host, &p, Container::Inventory, &item, false)? {
                    removed = false;
                }
            }
            Removal::container_update(host, &p, Container::Inventory)?;
            if removed && add_constant(host, &p, SILVERLIGHT)? {
                content::Services::animate(host, Actor::Npc(&n), Anim::new(4608))?;
                content::Services::animate(host, Actor::Player(&p), Anim::new(4604))?;
                quest(host, &p, QuestCall::SetStage(30))?;
            }
        }
        13 => {
            let n = npc()?;
            Host::sp_npc_walk_reset(host, &n)?;
            Host::sp_unlock(host, Actor::Npc(&n))?;
            j::item(
                host,
                &this,
                SILVERLIGHT,
                "Sir Prysin hands you a very shiny sword.",
            )?;
            this.set_stage(302);
            Host::sp_unlock(host, Actor::Player(&p))?;
            return Ok(true);
        }
        _ => {}
    }
    Ok(false)
}

/// `SirPyrsinDialogue`: its `id` field (the NPC id it speaks as).
#[derive(Default)]
pub struct SirPyrsinDialogue {
    id: std::sync::atomic::AtomicI32,
}

impl<H: content::Host> PluginBody<H> for SirPyrsinDialogue {
    fn class_name(&self) -> &str {
        "SirPyrsinDialogue"
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(IDS.to_vec())
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, SirPyrsinDialogue::default()).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        match args.first().ok_or(Error::Index)? {
            d::Arg::Npc(n) => {
                this.set_npc(Some(n.clone()));
                let id = d::Host::npc_id(host, n)?;
                self.id.store(id, std::sync::atomic::Ordering::Relaxed);
            }
            d::Arg::Int(v) => self.id.store(*v, std::sync::atomic::Ordering::Relaxed),
            _ => {}
        }
        let p = player_of(this)?;
        quest(host, &p, QuestCall::Get)?;
        match quest(host, &p, QuestCall::Stage)? {
            30 => {
                npc(host, this, &["Have you sorted that demon out yet?"])?;
                this.set_stage(0);
            }
            20 => {
                if args.len() > 1 {
                    say(host, this, &["That must be the key Sir Prysin dropped."])?;
                    this.set_stage(800);
                    return Ok(true);
                }
                npc(host, this, &["So how are you doing with getting the keys?"])?;
                this.set_stage(0);
            }
            _ => {
                npc(host, this, &["Hello, who are you?"])?;
                this.set_stage(0);
            }
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let p = player_of(this)?;
        match quest(host, &p, QuestCall::Stage)? {
            30 => stage_30(host, this, &p)?,
            20 => stage_20(host, this, &p, button)?,
            10 => stage_10(host, this, &p, button)?,
            _ => handle_default(host, this, &p, button)?,
        }
        Ok(true)
    }
}

fn stage_30<H: content::Host>(host: &mut H, this: &Plugin<H>, p: &NodeHandle) -> Result<()> {
    match this.stage() {
        0 => {
            if !holds(host, p, Container::Inventory, SILVERLIGHT)?
                && !holds(host, p, Container::Bank, SILVERLIGHT)?
                && !holds(host, p, Container::Equipment, SILVERLIGHT)?
            {
                say(host, this, &["Not yet. And I, um, lost Silverlight."])?;
                this.set_stage(1);
            } else {
                say(host, this, &["No, not yet."])?;
                this.set_stage(3);
            }
        }
        1 => {
            if add_constant(host, p, SILVERLIGHT)? {
                let l = [
                    "Yes, I know, someone returned it to me. Take better",
                    "care of it this time.",
                ];
                npc(host, this, &l)?;
                this.set_stage(2);
            }
        }
        2 | 4 | 302 => this.end(host)?,
        3 => {
            let l = [
                "Well get on with it. He'll be pretty powerful when he",
                "gets to full strength.",
            ];
            npc(host, this, &l)?;
            this.set_stage(4);
        }
        _ => {}
    }
    Ok(())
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
            if holds(host, p, Container::Inventory, FIRST_KEY)?
                && holds(host, p, Container::Inventory, SECOND_KEY)?
                && holds(host, p, Container::Inventory, THIRD_KEY)?
            {
                say(host, this, &["I've got all three keys!"])?;
                to(300);
            } else {
                say(host, this, &["I haven't found them all yet."])?;
                to(1);
            }
        }
        1 => {
            options(
                host,
                this,
                &[
                    "Can you remind me where all the keys were again?",
                    "I'm still looking.",
                ],
            )?;
            to(2);
        }
        2 => match button {
            1 => {
                say(
                    host,
                    this,
                    &["Can you remind me where all the keys were again?"],
                )?;
                to(62);
            }
            2 => {
                say(host, this, &["I'm still looking."])?;
                to(20);
            }
            _ => {}
        },
        20 => {
            npc(host, this, &["Ok, tell me when you've got them all."])?;
            to(21);
        }
        21 | 65 | 302 | 801 => this.end(host)?,
        62 => {
            let l = [
                "I kept one of the keys. I gave the other two to other",
                "people for safe keeping.",
            ];
            npc(host, this, &l)?;
            to(63);
        }
        63 => {
            npc(
                host,
                this,
                &["One I gave to Rovin, the captain of the palace guard."],
            )?;
            to(64);
        }
        64 => {
            npc(host, this, &["I gave the other to the wizard Traiborn."])?;
            to(65);
        }
        300 => {
            npc(host, this, &["Excellent! Now I can give you Silverlight."])?;
            to(301);
        }
        301 => {
            if content::Services::container_free_slots(host, p, Container::Inventory)? == 0 {
                npc(
                    host,
                    this,
                    &["You don't have any inventory space for Silverlight."],
                )?;
                to(302);
                return Ok(());
            }
            this.close(host)?;
            Host::sp_lock(host, Actor::Player(p))?;
            let pulse = SilverlightPulse {
                counter: 0,
                plugin: this.clone(),
            };
            Host::sp_submit_pulse(host, p, pulse)?;
        }
        800 => {
            let l = [
                "I don't seem to be able to reach it. I wonder if I can",
                "dislodge it somehow. That way it may go down into the",
                "sewers.",
            ];
            say(host, this, &l)?;
            to(801);
        }
        _ => {}
    }
    Ok(())
}

fn stage_10<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    p: &NodeHandle,
    button: i32,
) -> Result<()> {
    let to = |stage: i32| this.set_stage(stage);
    match this.stage() {
        0 => {
            let l = [
                "I am a mighty adventurer. Who are you?",
                "I'm not sure, I was hoping you could tell me.",
                "Gypsy Aris said I should come and talk to you.",
            ];
            options(host, this, &l)?;
            to(1);
        }
        1 => match button {
            1 | 2 => handle_default(host, this, p, button)?,
            3 => {
                say(
                    host,
                    this,
                    &["Gypsy Aris said I should come and talk to you."],
                )?;
                to(2);
            }
            _ => {}
        },
        2 => {
            let l = [
                "Gypsy Aris? Is she still alive? I remember her from",
                "when I was pretty young. Well what do you need to",
                "talk to me about?",
            ];
            npc(host, this, &l)?;
            to(3);
        }
        3 => {
            options(
                host,
                this,
                &[
                    "I need to find the Silverlight.",
                    "Yes, she is still alive.",
                ],
            )?;
            to(4);
        }
        4 => match button {
            1 => {
                say(host, this, &["I need to find the Silverlight."])?;
                to(40);
            }
            2 => {
                say(
                    host,
                    this,
                    &["Yes, she is still alive. She lives right outside the castle!"],
                )?;
                to(50);
            }
            _ => {}
        },
        40 => {
            npc(host, this, &["What do you need to find that for?"])?;
            to(41);
        }
        41 => {
            say(host, this, &["I need it to fight Delrith."])?;
            to(42);
        }
        42 => {
            let l = [
                "Delrith? I thought the world was rid of him, thanks to",
                "my great-grandfather.",
            ];
            npc(host, this, &l)?;
            to(43);
        }
        43 => {
            let l = [
                "Well, the gypsy's crystal ball seems to think otherwise.",
                "He's back and unfortunately I've got to deal with him.",
            ];
            options(host, this, &l)?;
            to(44);
        }
        44 => match button {
            1 => {
                say(
                    host,
                    this,
                    &["Well the gypsy's crystal ball seems to think otherwise."],
                )?;
                to(45);
            }
            2 => {
                say(
                    host,
                    this,
                    &["He's back and unfortunately I've got to deal with him."],
                )?;
                to(48);
            }
            _ => {}
        },
        45 => {
            npc(
                host,
                this,
                &["Well if the ball says so, I'd better help you."],
            )?;
            to(46);
        }
        46 => {
            npc(host, this, &["The problem is getting Silverlight."])?;
            to(47);
        }
        47 => {
            say(host, this, &["You mean you don't have it?"])?;
            to(60);
        }
        48 => {
            let l = [
                "You don't look up to much. I suppose Silverlight may be",
                "good enough to carry you though though.",
            ];
            npc(host, this, &l)?;
            to(46);
        }
        60 => {
            let l = [
                "Oh I do have it, but it is so powerful that the king",
                "made me put it in a special box which needs three",
                "different keys to open it. That way it won't fall into the",
                "wrong hands.",
            ];
            npc(host, this, &l)?;
            to(61);
        }
        61 => {
            say(host, this, &["And why is this a problem?"])?;
            to(62);
        }
        62 => {
            let l = [
                "I kept one of the keys. I gave the other two to other",
                "people for safe keeping.",
            ];
            npc(host, this, &l)?;
            to(63);
        }
        63 => {
            npc(
                host,
                this,
                &["One I gave to Rovin, the captain of the palace guard."],
            )?;
            to(64);
        }
        64 => {
            npc(host, this, &["I gave the other to the wizard Traiborn."])?;
            to(65);
        }
        65 => {
            say(host, this, &["Can you give me your key?"])?;
            to(66);
        }
        66 => {
            npc(host, this, &["Um.... ah...."])?;
            to(67);
        }
        67 => {
            npc(host, this, &["Well there's a problem there as well."])?;
            to(68);
        }
        68 => {
            let l = [
                "I managed to drop the key in the drain just outside the",
                "palace kitchen. It is just inside and I can't reach it.",
            ];
            npc(host, this, &l)?;
            to(69);
        }
        69 => {
            say(host, this, &["So what does the drain lead to?"])?;
            to(70);
        }
        70 => {
            let l = [
                "It is the drain for the drainpipe running from the sink",
                "in the kitchen down to the palace sewers.",
            ];
            npc(host, this, &l)?;
            to(71);
        }
        71 => {
            let l = [
                "Where can I find Captain Rovin?",
                "Where does the wizard live?",
                "Well I'd better go key hunting.",
            ];
            options(host, this, &l)?;
            to(72);
        }
        72 => match button {
            1 => {
                say(host, this, &["Where can I find Captain Rovin?"])?;
                to(110);
            }
            2 => {
                say(host, this, &["Where does the wizard live?"])?;
                to(120);
            }
            3 => {
                say(host, this, &["Well I'd better go key hunting."])?;
                to(130);
            }
            _ => {}
        },
        130 => {
            npc(host, this, &["Ok, goodbye."])?;
            to(131);
        }
        131 => {
            quest(host, p, QuestCall::SetStage(20))?;
            this.end(host)?;
        }
        120 => {
            npc(host, this, &["Wizard Traiborn?"])?;
            to(121);
        }
        121 => {
            let l = [
                "He is one of the wizards who lives in the tower on the",
                "little island just south coast. I believe his",
                "quarters are on the first floor of the tower.",
            ];
            npc(host, this, &l)?;
            to(122);
        }
        122 => {
            options(
                host,
                this,
                &[
                    "Where can I find Captain Rovin?",
                    "Well I'd better go key hunting.",
                ],
            )?;
            to(123);
        }
        123 => match button {
            1 => {
                say(host, this, &["Where can I find Captain Rovin?"])?;
                to(110);
            }
            2 => {
                say(host, this, &["Well I'd better go key hunting."])?;
                to(130);
            }
            _ => {}
        },
        110 => {
            let l = [
                "Captain Rovin lives at the top of the guards' quarters in",
                "the north-west wing of this palace.",
            ];
            npc(host, this, &l)?;
            to(111);
        }
        111 => {
            let l = [
                "Can you give me your key?",
                "Where does the wizard live?",
                "Well I'd better go key hunting.",
            ];
            options(host, this, &l)?;
            to(112);
        }
        112 => match button {
            1 => {
                say(host, this, &["Can you give me your key?"])?;
                to(66);
            }
            2 => {
                say(host, this, &["Where does the wizard live?"])?;
                to(120);
            }
            3 => {
                say(host, this, &["Well I'd better go key hunting."])?;
                to(130);
            }
            _ => {}
        },
        50 => {
            let l = [
                "Oh , is that the same gypsy? I would have thought she",
                "would have died by now. She was pretty old when I",
                "was a lad.",
            ];
            npc(host, this, &l)?;
            to(51);
        }
        51 => {
            npc(host, this, &["Anyway, what can I do for you?"])?;
            to(52);
        }
        52 => {
            say(host, this, &["I need to find the Silverlight."])?;
            to(40);
        }
        _ => handle_default(host, this, p, button)?,
    }
    Ok(())
}

/// `handleDefault(buttonId)`.
fn handle_default<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    p: &NodeHandle,
    button: i32,
) -> Result<()> {
    let to = |stage: i32| this.set_stage(stage);
    match this.stage() {
        0 => {
            if quest(host, p, QuestCall::ApiStage)? == 100 {
                let l = [
                    "I am a mighty adventurer. Who are you?",
                    "I'm not sure, I was hoping you could tell me.",
                    "Hey can you give me another Silverlight",
                ];
                options(host, this, &l)?;
            } else {
                let l = [
                    "I am a mighty adventurer. Who are you?",
                    "I'm not sure, I was hoping you could tell me.",
                ];
                options(host, this, &l)?;
            }
            to(1);
        }
        1 => match button {
            1 => {
                say(host, this, &["I am a mighty adventurer, Who are you?"])?;
                to(10);
            }
            2 => {
                say(
                    host,
                    this,
                    &["I'm not sure, I was hoping you could tell me."],
                )?;
                to(20);
            }
            3 => {
                // hasAnItem(player, SILVERLIGHT).getContainer() != null.
                if content::Services::api_has_an_item(host, p, &[SILVERLIGHT], false, false)?
                    .is_some()
                {
                    npc(host, this, &["You already have Silverlight"])?;
                    to(END_DIALOGUE);
                } else {
                    npc_plain(host, this, &["I can sell you another one for 500GP"])?;
                    to(30);
                }
            }
            _ => {}
        },
        10 => {
            npc(
                host,
                this,
                &["I am Sir Prysin. A bold and famous knight of the", "realm."],
            )?;
            to(11);
        }
        11 | 21 => this.end(host)?,
        20 => {
            npc(host, this, &["Well I've never met you before."])?;
            to(21);
        }
        30 => {
            if content::Services::api_in_inventory(host, p, COINS, PRICE)? {
                let coins = crate::world::dialogue_dsl::Host::new_item_amount(host, COINS, PRICE)?;
                if content::Services::api_remove_item(
                    host,
                    p,
                    ItemArg::Item(&coins),
                    ApiContainer::Inventory,
                )? {
                    content::Services::api_add_item(
                        host,
                        p,
                        SILVERLIGHT,
                        1,
                        ApiContainer::Inventory,
                    )?;
                    send_item_dialogue(
                        host,
                        p,
                        SILVERLIGHT,
                        "Sir Prysin gives you another Silverlight",
                    )?;
                    to(END_DIALOGUE);
                }
            } else {
                npc(
                    host,
                    this,
                    &["Come back when you have 500GP to buy another one."],
                )?;
                to(END_DIALOGUE);
            }
        }
        _ => {}
    }
    Ok(())
}
