//! The native-only dialogue line wrap (world/dialogue/wrap.rs,
//! docs/dialogue-line-wrap.md): an intentional difference, on by default.
//! A recording host captures every call the interpreter makes; with the wrap
//! off (`Interpreter::new` or `with_line_wrap(.., None)`) the calls must equal
//! the original body's, which the dialogue and plain-dialogue corpora pin.
use rs09_server::{
    scripts::Location,
    world::{
        dialogue::{
            self as d, Entity, Error, Event, Host, Interpreter, Lines, LogLevel, NodeHandle,
            Registry, Result, ScriptValue, Text,
            wrap::{LINE_LIMIT, LineWrap, wrap_lines},
        },
        player_walk::State,
    },
};
use std::sync::Arc;

const WOODSMAN_AXE: &str = "Bronze axes are easy to get, simply go visit Bob in his shop in Lumbridge, or talk to me if you have mislaid yours.";

fn utf16(s: &str) -> Text {
    s.encode_utf16().collect()
}
fn lines(strings: &[&str]) -> Lines {
    Lines::new(strings.iter().map(|s| Some(utf16(s))).collect())
}
fn plain(text: &Option<Text>) -> String {
    text.as_deref()
        .map(String::from_utf16_lossy)
        .unwrap_or("null".into())
}

#[derive(Default)]
struct Recorder {
    calls: Vec<String>,
    interpreter: Option<Interpreter<Recorder>>,
}
impl Recorder {
    fn rec(&mut self, call: String) -> Result<()> {
        self.calls.push(call);
        Ok(())
    }
}
impl Host for Recorder {
    type Npc = i32;
    type Item = i32;
    type ItemDefinition = i32;
    type Dispatch = ();
    type Manager = ();
    type Component = i32;
    type WalkingQueue = ();
    type PulseManager = ();

    fn interpreter(&mut self, _: &NodeHandle) -> Result<Option<Interpreter<Self>>> {
        Ok(self.interpreter.clone())
    }
    fn dispatch(&mut self, _: &NodeHandle) -> Result<()> {
        Ok(())
    }
    fn manager(&mut self, _: &NodeHandle) -> Result<()> {
        Ok(())
    }
    fn username(&mut self, _: &NodeHandle) -> Result<Option<Text>> {
        Ok(Some(utf16("Tester")))
    }
    fn is_male(&mut self, _: &NodeHandle) -> Result<bool> {
        Ok(true)
    }
    fn is_debug(&mut self, _: &NodeHandle) -> Result<bool> {
        Ok(false)
    }
    fn player_id(&mut self, _: &NodeHandle) -> Result<i32> {
        Ok(1)
    }
    fn send_message(&mut self, _: &NodeHandle, m: Text) -> Result<()> {
        self.rec(format!("message {}", plain(&Some(m))))
    }
    fn set_attribute(&mut self, _: &NodeHandle, key: &str, v: d::Attribute) -> Result<()> {
        self.rec(format!("attribute {key} {v:?}"))
    }
    fn dispatch_event(&mut self, _: &NodeHandle, _: Event<Self>) -> Result<()> {
        self.rec("event".into())
    }
    fn send_string(&mut self, _: (), t: Option<Text>, i: i32, c: i32) -> Result<()> {
        self.rec(format!("string {i}:{c} {}", plain(&t)))
    }
    fn send_interface_config(&mut self, _: (), i: i32, c: i32, h: bool) -> Result<()> {
        self.rec(format!("config {i}:{c} {h}"))
    }
    fn send_animation_interface(&mut self, _: (), a: i32, i: i32, c: i32) -> Result<()> {
        self.rec(format!("animation {a} {i}:{c}"))
    }
    fn send_item_on_interface(&mut self, _: (), it: i32, n: i32, i: i32, c: i32) -> Result<()> {
        self.rec(format!("item {it}x{n} {i}:{c}"))
    }
    fn send_npc_on_interface(&mut self, _: (), n: i32, i: i32, c: i32) -> Result<()> {
        self.rec(format!("npc {n} {i}:{c}"))
    }
    fn send_player_on_interface(&mut self, _: (), i: i32, c: i32) -> Result<()> {
        self.rec(format!("player {i}:{c}"))
    }
    fn send_reposition_on_interface(
        &mut self,
        _: (),
        i: i32,
        c: i32,
        x: i32,
        y: i32,
    ) -> Result<()> {
        self.rec(format!("reposition {i}:{c} {x},{y}"))
    }
    fn send_angle_on_interface(
        &mut self,
        _: (),
        i: i32,
        c: i32,
        z: i32,
        p: i32,
        y: i32,
    ) -> Result<()> {
        self.rec(format!("angle {i}:{c} {z} {p} {y}"))
    }
    fn send_run_script(&mut self, _: (), id: i32, t: &str, _: Vec<ScriptValue>) -> Result<()> {
        self.rec(format!("script {id} {t}"))
    }
    fn open_chatbox(&mut self, _: (), i: i32) -> Result<()> {
        self.rec(format!("open {i}"))
    }
    fn close_chatbox(&mut self, _: ()) -> Result<()> {
        self.rec("close".into())
    }
    fn chatbox(&mut self, _: ()) -> Result<Option<i32>> {
        // The last opened chatbox, or the plain chat (137) before any.
        Ok(self
            .calls
            .iter()
            .rev()
            .find_map(|c| c.strip_prefix("open ").map(|i| i.parse().unwrap()))
            .or(Some(137)))
    }
    fn component_id(&mut self, c: &i32) -> Result<i32> {
        Ok(*c)
    }
    fn has_close_event(&mut self, _: &i32) -> Result<bool> {
        Ok(false)
    }
    fn npc_id(&mut self, n: &i32) -> Result<i32> {
        Ok(*n)
    }
    fn shown_npc(&mut self, n: &i32, _: Option<&NodeHandle>) -> Result<i32> {
        Ok(*n)
    }
    fn set_dialogue_player(&mut self, _: &i32, _: Option<&NodeHandle>) -> Result<()> {
        Ok(())
    }
    fn walking_queue(&mut self, _: &i32) -> Result<()> {
        Ok(())
    }
    fn reset_walking_queue(&mut self, _: ()) -> Result<()> {
        Ok(())
    }
    fn pulse_manager(&mut self, _: &i32) -> Result<()> {
        Ok(())
    }
    fn clear_pulses(&mut self, _: ()) -> Result<()> {
        Ok(())
    }
    fn npc_name(&mut self, _: i32) -> Result<Option<Text>> {
        Ok(Some(utf16("Woodsman tutor")))
    }
    fn item_definition(&mut self, id: i32) -> Result<i32> {
        Ok(id)
    }
    fn model_zoom(&mut self, _: &i32) -> Result<i32> {
        Ok(1200)
    }
    fn model_rotation_x(&mut self, _: &i32) -> Result<i32> {
        Ok(100)
    }
    fn model_rotation_y(&mut self, _: &i32) -> Result<i32> {
        Ok(200)
    }
    fn definition_name(&mut self, _: &i32) -> Result<Option<Text>> {
        Ok(Some(utf16("Bronze axe")))
    }
    fn destroy_message(&mut self, _: &i32) -> Result<Option<Text>> {
        Ok(None)
    }
    fn new_item(&mut self, id: i32) -> Result<i32> {
        Ok(id)
    }
    fn item_id(&mut self, i: &i32) -> Result<i32> {
        Ok(*i)
    }
    fn item_amount(&mut self, _: &i32) -> Result<i32> {
        Ok(1)
    }
    fn server_name(&mut self) -> Result<Option<Text>> {
        Ok(Some(utf16("2009scape")))
    }
    fn log(&mut self, origin: &str, level: LogLevel, m: Text) -> Result<()> {
        self.rec(format!("log {origin} {level:?} {}", plain(&Some(m))))
    }
    fn stderr(&mut self, m: Text) -> Result<()> {
        self.rec(format!("stderr {}", plain(&Some(m))))
    }
    fn stack_trace(&mut self, e: &Error) -> Result<()> {
        self.rec(format!("trace {e:?}"))
    }
}

/// What to send, one interpreter method per variant.
#[derive(Clone, Copy)]
enum Send {
    Item,
    DoubleItem,
    Npc,
    Player,
    Plain,
    PlainMessage,
}
const ALL: [Send; 6] = [
    Send::Item,
    Send::DoubleItem,
    Send::Npc,
    Send::Player,
    Send::Plain,
    Send::PlainMessage,
];

/// How the interpreter is made: `Interpreter::new`, `with_line_wrap(None)`
/// or `with_line_wrap(Some(wrap))`.
enum Made {
    New,
    NoWrap,
    Wrap(Arc<LineWrap>),
}

/// Sends `strings` with `send` through an interpreter made as `made` and
/// returns every host call.
fn run(made: Made, send: Send, strings: &[&str]) -> Vec<String> {
    let l = lines(strings);
    let mut state = State::default();
    let id = state.add(0, Location::new(3233, 3204, 0), [1, 2, 3, 4]);
    let player = state.retain_node(id).unwrap();
    let interpreter = match made {
        Made::New => Interpreter::new(Some(player.clone()), Registry::new()),
        Made::NoWrap => Interpreter::with_line_wrap(Some(player.clone()), Registry::new(), None),
        Made::Wrap(w) => {
            Interpreter::with_line_wrap(Some(player.clone()), Registry::new(), Some(w))
        }
    };
    let mut host = Recorder {
        interpreter: Some(interpreter.clone()),
        ..Default::default()
    };
    let h = &mut host;
    let sent = match send {
        Send::Item => interpreter.send_item_message_id(h, 1351, &l).map(drop),
        Send::DoubleItem => interpreter
            .send_double_item_message_ids(h, 1349, 1353, &l)
            .map(drop),
        Send::Npc => interpreter
            .send_dialogues(h, 4906, 9827, false, &l)
            .map(drop),
        Send::Player => interpreter
            .send_dialogues_for(h, Some(&Entity::Player(player.clone())), 9827, &l)
            .map(drop),
        Send::Plain => interpreter.send_dialogue(h, Some(&l)).map(drop),
        Send::PlainMessage => interpreter.send_plain_message(h, true, &l).map(drop),
    };
    sent.unwrap_or_else(|e| panic!("{e:?} after {:#?}", host.calls));
    drop(state);
    host.calls
}
fn on() -> Made {
    Made::Wrap(Arc::new(LineWrap::new()))
}
fn strings_of(calls: &[String], interface: i32) -> Vec<String> {
    let prefix = format!("string {interface}:");
    calls
        .iter()
        .filter_map(|c| c.strip_prefix(&prefix))
        .map(str::to_owned)
        .collect()
}
const AXE_LINES: [&str; 3] = [
    "Bronze axes are easy to get, simply go visit Bob in",
    "his shop in Lumbridge, or talk to me if you have",
    "mislaid yours.",
];

#[test]
fn woodsman_bronze_axe_line_becomes_a_three_line_item_message() {
    let off = run(Made::New, Send::Item, &[WOODSMAN_AXE]);
    // The original: one string, interface 241, the whole text in 241:4.
    assert!(off.contains(&"open 241".to_owned()), "{off:#?}");
    assert!(off.contains(&format!("string 241:4 {WOODSMAN_AXE}")));

    let wrapped = run(on(), Send::Item, &[WOODSMAN_AXE]);
    assert!(wrapped.contains(&"open 243".to_owned()), "{wrapped:#?}");
    assert!(!wrapped.iter().any(|c| c.contains(" 241")));
    assert_eq!(
        strings_of(&wrapped, 243),
        [
            "3 ".to_owned(),
            format!("4 {}", AXE_LINES[0]),
            format!("5 {}", AXE_LINES[1]),
            format!("6 {}", AXE_LINES[2]),
        ]
    );
    // Exactly the calls the original makes for the three lines passed apart.
    assert_eq!(wrapped, run(Made::New, Send::Item, &AXE_LINES));
}

#[test]
fn every_sender_wraps_a_wide_dialogue_like_the_lines_passed_separately() {
    let parts = wrap_lines(&[Some(utf16(WOODSMAN_AXE))]).unwrap().unwrap();
    let parts: Vec<String> = parts.iter().map(plain).collect();
    assert_eq!(parts, AXE_LINES);
    for send in ALL {
        assert_eq!(
            run(on(), send, &[WOODSMAN_AXE]),
            run(Made::New, send, &AXE_LINES)
        );
        // A dialogue with a wide line among short ones is reflowed whole.
        let mixed = run(on(), send, &["Hello.", WOODSMAN_AXE]);
        let apart = run(
            Made::New,
            send,
            &[
                "Hello. Bronze axes are easy to get, simply go visit",
                "Bob in his shop in Lumbridge, or talk to me if you",
                "have mislaid yours.",
            ],
        );
        assert_eq!(mixed, apart);
    }
}

#[test]
fn a_line_within_the_limit_is_sent_unchanged() {
    let short = "Bronze axes are easy to get.";
    let exact: String = "x ".repeat(LINE_LIMIT as usize / 2);
    let exact = exact.trim_end().to_owned() + "x";
    assert_eq!(exact.len(), LINE_LIMIT as usize);
    for strings in [
        &[short][..],
        &[exact.as_str()],
        &[short, short, short, short],
    ] {
        for send in ALL {
            assert_eq!(run(on(), send, strings), run(Made::New, send, strings));
        }
    }
    // Tags do not count towards the width, as in DialUtils.
    let tagged = format!("<col=ff0000>{exact}</col>");
    assert_eq!(wrap_lines(&[Some(utf16(&tagged))]), None);
    // The caller's line object is kept when nothing is wrapped.
    assert!(matches!(
        LineWrap::new().apply(&lines(&[short])),
        d::wrap::Wrapped::Unchanged
    ));
}

#[test]
fn an_author_split_dialogue_is_reflowed_without_orphan_words() {
    // The Woodsman's stage 20: the original's two lines are 57 and 55 units.
    let cape = [
        "This is a Skillcape of Woodcutting. Only a person who has",
        "achieved the highest possible level in a skill can wear one.",
    ];
    let wrapped = wrap_lines(&cape.map(|s| Some(utf16(s)))).unwrap().unwrap();
    assert_eq!(
        wrapped.iter().map(plain).collect::<Vec<_>>(),
        [
            "This is a Skillcape of Woodcutting. Only a person who",
            "has achieved the highest possible level in a skill can",
            "wear one.",
        ]
    );
    // A null line is never reflowed (the original sends "null" for it).
    assert_eq!(wrap_lines(&[Some(utf16(WOODSMAN_AXE)), None]), None);
}

#[test]
fn more_than_four_lines_falls_back_to_the_original_and_logs_once() {
    // Joined, the two lines need five.
    let long = [WOODSMAN_AXE, WOODSMAN_AXE];
    let wrap = Arc::new(LineWrap::new());
    let first = run(Made::Wrap(wrap.clone()), Send::Item, &long);
    let original = run(Made::New, Send::Item, &long);
    // The original's calls, preceded by one log line.
    assert!(
        first[0].starts_with("log DialogueLineWrap Warn dialogue too long to wrap (5 lines > 4)"),
        "{}",
        first[0]
    );
    assert_eq!(first[1..], original[..]);
    assert!(original.contains(&"open 242".to_owned()));
    // Logged once per text for the world's policy.
    assert_eq!(run(Made::Wrap(wrap), Send::Item, &long), original);
}

#[test]
fn with_the_option_off_every_sender_makes_the_original_calls() {
    for strings in [
        &[WOODSMAN_AXE][..],
        &["Short."],
        &[WOODSMAN_AXE, WOODSMAN_AXE],
    ] {
        for send in ALL {
            let new = run(Made::New, send, strings);
            assert_eq!(run(Made::NoWrap, send, strings), new);
            if strings[0] == WOODSMAN_AXE {
                // The wide line really goes out unsplit.
                assert!(new.iter().any(|c| c.ends_with(WOODSMAN_AXE)), "{new:#?}");
            }
        }
    }
}
