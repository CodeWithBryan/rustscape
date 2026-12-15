//! Tutorial Island's start and its skip (world::content::tutisland,
//! docs/tutorial-island.md): the replay of the JVM corpus fixtures/tutorial
//! (oracle/tutorial: TutorialLoginCheck, TutorialStage, TutorialDialogs,
//! CharacterDesign, SkippyNPC, SkipTutorialDialogue and
//! TutorialMagicTutorDialogue over the dialogue content kit with the
//! listener kit) over the kit's recording host, and the stage table's own
//! checks.
#[path = "../../../oracle/content-kit/hosts.rs"]
mod hosts;
#[path = "../../../oracle/content-kit/dialogue.rs"]
mod kit;
#[allow(dead_code)] // the tutorial replay uses only define_with and interact
#[path = "../../../oracle/content-kit/listener.rs"]
mod listener;
#[path = "../../../oracle/dialogue-dsl/native.rs"]
mod native;

use native::Model;
use rs09_server::world::{
    content::tutisland::{
        self as tut, Kept, Kind, Receiver, Tab, TeleportType, TutorialHost, design, magic_tutor,
        skippy, stage,
    },
    dialogue::{self as d, NodeHandle, Plugin},
};
use serde_json::{Value as J, json};

#[test]
fn the_progress_bar_is_the_originals() {
    assert_eq!(stage::progress(0), (0, 0));
    assert_eq!(stage::progress(1), (1, 1));
    assert_eq!(stage::progress(36), (50, 11));
    assert_eq!(stage::progress(71), (100, 21));
    // Every stage has a message, none past 71.
    assert!((0..=71).all(|s| stage::message(s).is_some()));
    assert!(stage::message(72).is_none() && stage::message(-1).is_none());
}

fn emit(m: &mut Model, name: &str, args: Vec<J>) -> d::Result<()> {
    m.emit(name, args)
}

/// The manager read (`player.interfaceManager`), then the call.
fn managed(m: &mut Model, name: &str, mut args: Vec<J>) -> d::Result<()> {
    m.emit("manager", vec![json!(0)])?;
    args.insert(0, json!(0));
    m.emit(name, args)
}

fn flag(m: &Model, key: &str) -> bool {
    m.source[key] == json!(true)
}

fn kind(k: Kind) -> J {
    json!(k.name())
}

/// The kept pulses and tasks (oracle/tutorial's GameWorld stand-in):
/// [delay, is pulse, what it does].
fn keep(m: &mut Model, delay: i32, pulse: bool, what: Kept) {
    let what = match what {
        Kept::LoginLoad => json!("login"),
        Kept::Stage33 => json!("33"),
        Kept::StageDialog(s) => json!(s),
    };
    let kept = m.kit.entry("tutorialKept").or_insert_with(|| json!([]));
    kept.as_array_mut()
        .unwrap()
        .push(json!([delay, pulse, what]));
}

/// The Appearance stand-in's gender: the case's `male` until changed.
fn male(m: &Model) -> bool {
    match m.kit.get("tutorialMale") {
        Some(J::Bool(b)) => *b,
        _ => m.source["male"] != json!(false),
    }
}

impl TutorialHost for Model {
    fn tutorial_total_level(&mut self, _: &NodeHandle) -> d::Result<i32> {
        emit(self, "totalLevel", vec![json!(0)])?;
        Ok(self.source["totalLevel"].as_i64().map_or(33, |v| v as i32))
    }
    fn tutorial_item_count(&mut self, _: &NodeHandle, k: Kind) -> d::Result<i32> {
        emit(self, "itemCount", vec![kind(k)])?;
        if let Some(v) = self.source["itemCounts"][k.name()].as_i64() {
            return Ok(v as i32);
        }
        // The kit Container's slots taken (only the inventory is ever given).
        if k != Kind::Inventory {
            return Ok(0);
        }
        let stackable: Vec<J> = self.source["stackable"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        Ok(self.source["inventory"]
            .as_object()
            .map(|items| {
                items
                    .iter()
                    .map(|(id, n)| {
                        let id: i64 = id.parse().unwrap();
                        if stackable.contains(&json!(id)) {
                            1
                        } else {
                            n.as_i64().unwrap() as i32
                        }
                    })
                    .sum()
            })
            .unwrap_or(0))
    }
    fn tutorial_clear(&mut self, _: &NodeHandle, k: Kind) -> d::Result<()> {
        emit(self, "clear", vec![kind(k)])
    }
    fn tutorial_add_all(&mut self, _: &NodeHandle, k: Kind, items: &[(i32, i32)]) -> d::Result<()> {
        let list: Vec<J> = items.iter().map(|(i, n)| json!([i, n])).collect();
        emit(self, "addAll", vec![kind(k), J::Array(list)])
    }
    fn tutorial_submit_pulse(&mut self, _: &NodeHandle, delay: i32, pulse: Kept) -> d::Result<()> {
        emit(self, "submitPulse", vec![json!(delay)])?;
        keep(self, delay, true, pulse);
        Ok(())
    }
    fn tutorial_run_task(&mut self, _: &NodeHandle, delay: i32, task: Kept) -> d::Result<()> {
        emit(self, "runTask", vec![json!(0), json!(delay), json!(1)])?;
        keep(self, delay, false, task);
        Ok(())
    }
    fn tutorial_hook(&mut self, _: &NodeHandle, r: Receiver) -> d::Result<()> {
        emit(self, "hook", vec![json!(0), json!(r.event())])
    }
    fn tutorial_unhook(&mut self, _: &NodeHandle, _: Receiver) -> d::Result<()> {
        emit(self, "unhook", vec![json!(0)])
    }
    fn tutorial_open_overlay(&mut self, _: &NodeHandle, id: i32) -> d::Result<()> {
        emit(self, "openOverlay", vec![json!(0), json!(id)])
    }
    fn tutorial_close_overlay(&mut self, _: &NodeHandle) -> d::Result<()> {
        emit(self, "closeOverlay", vec![json!(0)])
    }
    fn tutorial_interface_text(
        &mut self,
        _: &NodeHandle,
        text: &str,
        iface: i32,
        child: i32,
    ) -> d::Result<()> {
        let args = vec![json!(0), json!(text), json!(iface), json!(child)];
        emit(self, "interfaceText", args)
    }
    fn tutorial_lock(&mut self, _: &NodeHandle, ticks: i32) -> d::Result<()> {
        emit(self, "lock", vec![json!(0), json!(ticks)])
    }
    fn tutorial_lock_player(&mut self, _: &NodeHandle) -> d::Result<()> {
        emit(self, "lockPlayer", vec![json!(0)])
    }
    fn tutorial_unlock(&mut self, _: &NodeHandle) -> d::Result<()> {
        emit(self, "unlock", vec![json!(0)])
    }
    fn tutorial_teleport(
        &mut self,
        _: &NodeHandle,
        to: [i32; 3],
        kind: TeleportType,
    ) -> d::Result<()> {
        emit(
            self,
            "teleport",
            vec![json!(0), json!(to), json!(kind.name())],
        )
    }
    fn tutorial_stop_walk(&mut self, _: &NodeHandle) -> d::Result<()> {
        emit(self, "stopWalk", vec![json!(0)])
    }
    fn tutorial_lock_movement(&mut self, _: &NodeHandle, ticks: i32) -> d::Result<()> {
        emit(self, "lockMovement", vec![json!(0), json!(ticks)])
    }
    fn tutorial_unlock_movement(&mut self, _: &NodeHandle) -> d::Result<()> {
        emit(self, "unlockMovement", vec![json!(0)])
    }
    fn tutorial_tabs(&mut self, _: &NodeHandle) -> d::Result<()> {
        managed(self, "tabs", vec![])
    }
    fn tutorial_remove_tabs(&mut self, _: &NodeHandle, tabs: &[i32]) -> d::Result<()> {
        managed(self, "removeTabs", vec![json!(tabs)])
    }
    fn tutorial_open_tab(&mut self, _: &NodeHandle, tab: Tab) -> d::Result<()> {
        match tab {
            // `Component(id)`: a component of the snapshot's `comps`.
            // `Component(id)`, made after the manager's read: a component
            // of the snapshot's `comps`.
            Tab::Id(id) => {
                emit(self, "manager", vec![json!(0)])?;
                self.new_component(id);
                emit(self, "openTab", vec![json!(0), json!(id)])
            }
            Tab::Weapon => managed(self, "openTab", vec![json!("WeaponInterface")]),
            Tab::SpellBook => {
                emit(self, "manager", vec![json!(0)])?;
                emit(self, "spellBook", vec![])?;
                let book = self.source["spellBook"].as_i64().map_or(192, |v| v as i32);
                self.new_component(book);
                emit(self, "openTab", vec![json!(0), json!(book)])
            }
        }
    }
    fn tutorial_restore_tabs(&mut self, _: &NodeHandle) -> d::Result<()> {
        managed(self, "restoreTabs", vec![])
    }
    fn tutorial_set_viewed_tab(&mut self, _: &NodeHandle, index: i32) -> d::Result<()> {
        managed(self, "setViewedTab", vec![json!(index)])
    }
    fn tutorial_open_component(&mut self, _: &NodeHandle, id: i32) -> d::Result<Option<usize>> {
        managed(self, "openComponent", vec![json!(id)])?;
        Ok(Some(self.new_component(id)))
    }
    fn tutorial_close_interface(&mut self, _: &NodeHandle) -> d::Result<()> {
        managed(self, "closeInterface", vec![])
    }
    fn tutorial_weapon_extension(&mut self, _: &NodeHandle) -> d::Result<bool> {
        emit(
            self,
            "getExtension",
            vec![json!(0), json!("WeaponInterface")],
        )?;
        Ok(self.kit.contains_key("tutorialWeapon"))
    }
    fn tutorial_new_weapon_extension(&mut self, _: &NodeHandle) -> d::Result<()> {
        // WeaponInterface is a Component (of id 0 in the stand-in).
        self.new_component(0);
        emit(self, "newWeaponInterface", vec![json!(0)])?;
        emit(
            self,
            "addExtension",
            vec![json!(0), json!("WeaponInterface")],
        )?;
        self.kit.insert("tutorialWeapon".into(), json!(true));
        Ok(())
    }
    fn tutorial_find_npc(&mut self, id: i32) -> d::Result<Option<usize>> {
        emit(self, "findNPC", vec![json!(id)])?;
        Ok(self.source["npcs"]
            .as_array()
            .and_then(|npcs| npcs.iter().position(|n| *n == json!(id))))
    }
    fn tutorial_hint_npc(&mut self, _: &NodeHandle, npc: &usize) -> d::Result<i32> {
        emit(
            self,
            "registerHintIcon",
            vec![json!(0), json!(["npc", npc])],
        )?;
        Ok(next_slot(self))
    }
    fn tutorial_hint_free_slot(&mut self, _: &NodeHandle) -> d::Result<i32> {
        emit(self, "freeSlot", vec![json!(0)])?;
        Ok(self.source["freeSlot"].as_i64().map_or(0, |v| v as i32))
    }
    fn tutorial_hint_at(
        &mut self,
        _: &NodeHandle,
        at: [i32; 3],
        slot: i32,
        height: i32,
    ) -> d::Result<i32> {
        let args = vec![
            json!(0),
            json!(at),
            json!(1),
            json!(-1),
            json!(slot),
            json!(height),
            json!(3),
        ];
        emit(self, "registerHintIcon", args)?;
        Ok(next_slot(self))
    }
    fn tutorial_hint_remove(&mut self, _: &NodeHandle, slot: i32) -> d::Result<()> {
        emit(self, "removeHintIcon", vec![json!(0), json!(slot)])
    }
    fn tutorial_appearance_male(&mut self, _: &NodeHandle) -> d::Result<bool> {
        emit(self, "appearanceMale", vec![json!(0)])?;
        Ok(male(self))
    }
    fn tutorial_gender_male(&mut self, _: &NodeHandle) -> d::Result<bool> {
        emit(self, "gender", vec![json!(0)])?;
        Ok(male(self))
    }
    fn tutorial_change_gender(&mut self, _: &NodeHandle, is_male: bool) -> d::Result<()> {
        emit(self, "changeGender", vec![json!(0), json!(gender(is_male))])?;
        self.kit.insert("tutorialMale".into(), json!(is_male));
        Ok(())
    }
    fn tutorial_set_gender(&mut self, _: &NodeHandle, is_male: bool) -> d::Result<()> {
        emit(self, "setGender", vec![json!(0), json!(gender(is_male))])?;
        self.kit.insert("tutorialMale".into(), json!(is_male));
        Ok(())
    }
    fn tutorial_look(&mut self, _: &NodeHandle, part: i32) -> d::Result<i32> {
        emit(self, "look", vec![json!(0), json!(part)])?;
        Ok(self.source["looks"][part.to_string()]
            .as_i64()
            .map_or(0, |v| v as i32))
    }
    fn tutorial_color(&mut self, _: &NodeHandle, part: i32) -> d::Result<i32> {
        emit(self, "color", vec![json!(0), json!(part)])?;
        Ok(self.source["colors"][part.to_string()]
            .as_i64()
            .map_or(0, |v| v as i32))
    }
    fn tutorial_change_look(&mut self, _: &NodeHandle, part: i32, look: i32) -> d::Result<()> {
        emit(self, "changeLook", vec![json!(0), json!(part), json!(look)])
    }
    fn tutorial_change_color(&mut self, _: &NodeHandle, part: i32, color: i32) -> d::Result<()> {
        emit(
            self,
            "changeColor",
            vec![json!(0), json!(part), json!(color)],
        )
    }
    fn tutorial_appearance_sync(&mut self, _: &NodeHandle) -> d::Result<()> {
        emit(self, "appearanceSync", vec![json!(0)])
    }
    fn tutorial_is_artificial(&mut self, _: &NodeHandle) -> d::Result<bool> {
        emit(self, "isArtificial", vec![json!(0)])?;
        Ok(flag(self, "artificial"))
    }
    fn tutorial_toggle_mouse_button(&mut self, _: &NodeHandle) -> d::Result<()> {
        emit(self, "toggleMouseButton", vec![json!(0)])
    }
    fn tutorial_player_name(&mut self, _: &NodeHandle) -> d::Result<String> {
        emit(self, "name", vec![json!(0)])?;
        Ok("Player0".into())
    }
    fn tutorial_experience_multiplier(&mut self, _: &NodeHandle) -> d::Result<f64> {
        emit(self, "experienceMultiplier", vec![json!(0)])?;
        Ok(self
            .kit
            .get("tutorialRate")
            .and_then(J::as_f64)
            .unwrap_or(1.0))
    }
    fn tutorial_set_experience_multiplier(&mut self, _: &NodeHandle, rate: f64) -> d::Result<()> {
        emit(self, "setExperienceMultiplier", vec![json!(0), json!(rate)])?;
        self.kit.insert("tutorialRate".into(), json!(rate));
        Ok(())
    }
    fn tutorial_xp_rates(&mut self) -> d::Result<bool> {
        Ok(flag(self, "xpRates"))
    }
    fn tutorial_ironman_option(&mut self) -> d::Result<bool> {
        Ok(flag(self, "ironmanOption"))
    }
    fn tutorial_rules_enabled(&mut self) -> d::Result<bool> {
        Ok(flag(self, "rules"))
    }
    fn tutorial_default_clan(&mut self) -> d::Result<Option<bool>> {
        emit(self, "GameWorld.settings", vec![])?;
        if self.source.get("settings") == Some(&J::Null) {
            return Ok(None);
        }
        Ok(Some(flag(self, "defaultClan")))
    }
    fn tutorial_set_current_clan(&mut self, _: &NodeHandle, name: &str) -> d::Result<()> {
        emit(self, "currentClan", vec![json!(0), json!(name)])
    }
    fn tutorial_publish_join_clan(&mut self, clan: &str, username: &str) -> d::Result<()> {
        emit(
            self,
            "publish",
            vec![json!(format!("JoinClanRequest({clan}, {username})"))],
        )
    }
    fn tutorial_rules_and_info(&mut self, _: &NodeHandle) -> d::Result<()> {
        emit(self, "rulesAndInfo", vec![json!(0)])
    }
    fn tutorial_queue_relock(&mut self, _: &NodeHandle) -> d::Result<()> {
        let args = vec![json!(0), json!(4), json!("SOFT"), json!(false)];
        emit(self, "queueScript", args)
    }
}

fn gender(male: bool) -> &'static str {
    if male { "MALE" } else { "FEMALE" }
}

/// The HintIconManager stand-in's answer: the case's next `hintSlots`
/// entry (0 once they are used up).
fn next_slot(m: &mut Model) -> i32 {
    let used = m.kit.get("tutorialHints").and_then(J::as_u64).unwrap_or(0);
    m.kit.insert("tutorialHints".into(), json!(used + 1));
    m.source["hintSlots"][used as usize]
        .as_i64()
        .map_or(0, |v| v as i32)
}

/// The oracle's own actions (oracle/tutorial/ops) and the listener kit's.
fn extra(m: &mut Model, a: &J) -> Option<d::Result<J>> {
    let p = m.node.clone();
    let int = |key: &str| a[key].as_i64().unwrap() as i32;
    Some(match a["op"].as_str()? {
        "login" => tut::login_check(m, &p).map(|_| J::Null),
        "pulses" => pulses(m, &p),
        "stage" => stage::load(m, &p, int("stage"), a["login"] == json!(true)).map(|_| J::Null),
        "design" => design::open(m, &p).map(|_| J::Null),
        "designButton" => design::handle_buttons(m, &p, int("b")).map(|b| json!(b)),
        "skippyTick" => skippy::tick(m).and_then(|chat| {
            if let Some(chat) = chat {
                // SkippyNPC() is unregistered: its oid is -1.
                m.emit("sendChat", vec![json!(["npc", -1]), json!(chat)])?;
            }
            Ok(J::Null)
        }),
        // The op makes a DialogueCloseEvent of a new SkipTutorialDialogue(player),
        // whose DialoguePlugin constructor reads the interpreter.
        "preserve" => m
            .emit("interpreter", vec![json!(0)])
            .and_then(|_| stage::preserve(m, &p))
            .map(|_| J::Null),
        "define" => listener::define_with(m, magic_tutor::define_listeners::<Model>),
        "interact" => listener::interact_action(m, a),
        _ => return None,
    })
}

/// The kept pulses and tasks run, the least delay first (the first kept
/// among equals), each recorded before its body; how many ran.
fn pulses(m: &mut Model, p: &NodeHandle) -> d::Result<J> {
    let mut ran = 0;
    loop {
        let Some(list) = m
            .kit
            .get_mut("tutorialKept")
            .and_then(J::as_array_mut)
            .filter(|l| !l.is_empty())
        else {
            return Ok(json!(ran));
        };
        let mut next = 0;
        for i in 1..list.len() {
            if list[i][0].as_i64() < list[next][0].as_i64() {
                next = i;
            }
        }
        let kept = list.remove(next);
        let name = if kept[1] == json!(true) {
            "runPulse"
        } else {
            "runTaskBody"
        };
        m.emit(name, vec![kept[0].clone()])?;
        let what = match &kept[2] {
            J::String(s) if s == "login" => Kept::LoginLoad,
            J::String(_) => Kept::Stage33,
            stage => Kept::StageDialog(stage.as_i64().unwrap() as i32),
        };
        stage::run_kept(m, p, what)?;
        ran += 1;
    }
}

fn prototype(class: &str) -> Option<Plugin<Model>> {
    (class == skippy::DIALOGUE_CLASS).then(skippy::prototype)
}

/// The JVM corpus (fixtures/tutorial) replayed over the kit's recording
/// host with this port.
#[test]
fn replays_the_original_tutorial() {
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/tutorial");
    let read = |name: &str| std::fs::read_to_string(fixture.join(name)).unwrap();
    let corpus: &'static str = Box::leak(read("oracle.jsonl").into_boxed_str());
    kit::replay_extended(
        "tutorial",
        corpus,
        &read("provenance.json"),
        prototype,
        extra,
    );
}
