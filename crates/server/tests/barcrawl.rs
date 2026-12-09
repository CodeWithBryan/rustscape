//! Alfred Grimhand's Barcrawl (world::content::kandarin::barcrawl,
//! docs/barcrawl.md): the manager, its save hooks, the bar types' data,
//! messages and effects. No JVM corpus: these pin the original's bodies
//! (content/region/kandarin/barcrawl, read by hand).
use rs09_game_core::java_json::Json;
use rs09_server::world::content::kandarin::barcrawl::{
    self as bc, BARS, Effects, Manager, SaveError,
};

#[derive(Default)]
struct Rec {
    calls: Vec<String>,
    hitpoints: i32,
}

impl Effects for Rec {
    type Error = ();
    fn message(&mut self, text: &str) -> Result<(), ()> {
        self.calls.push(format!("message {text}"));
        Ok(())
    }
    fn chat(&mut self, text: &str) -> Result<(), ()> {
        self.calls.push(format!("chat {text}"));
        Ok(())
    }
    fn hit(&mut self, amount: i32) -> Result<(), ()> {
        self.calls.push(format!("hit {amount}"));
        Ok(())
    }
    fn level(&mut self, skill: i32) -> Result<i32, ()> {
        self.calls.push(format!("level {skill}"));
        Ok(self.hitpoints)
    }
    fn update_level(&mut self, skill: i32, amount: i32, maximum: i32) -> Result<(), ()> {
        self.calls
            .push(format!("update {skill} {amount} {maximum}"));
        Ok(())
    }
    fn player_dialogue(&mut self, text: &str) -> Result<(), ()> {
        self.calls.push(format!("dialogue {text}"));
        Ok(())
    }
    fn shake_camera(&mut self) -> Result<(), ()> {
        self.calls.push("shake".into());
        Ok(())
    }
    fn open_card(&mut self) -> Result<(), ()> {
        self.calls.push("open 220".into());
        Ok(())
    }
    fn card_string(&mut self, text: &str, child: i32) -> Result<(), ()> {
        self.calls.push(format!("string {child} {text}"));
        Ok(())
    }
}

#[test]
fn the_types_are_the_originals() {
    let npcs: Vec<&[i32]> = BARS.iter().map(|b| b.npcs).collect();
    assert_eq!(
        npcs,
        [
            &[733][..],
            &[848],
            &[735],
            &[739],
            &[737],
            &[738],
            &[731],
            &[568],
            &[3217, 736],
            &[734]
        ]
    );
    let coins: Vec<i32> = BARS.iter().map(|b| b.coins).collect();
    assert_eq!(coins, [50, 10, 15, 12, 8, 18, 10, 7, 70, 8]);
    assert_eq!(coins.iter().sum::<i32>(), 208);
    // The constants and ids agree with NPCTalkListener's table.
    for (i, (name, ids)) in rs09_server::world::npc_classes::talk::BARCRAWL_TYPES
        .iter()
        .enumerate()
    {
        assert_eq!(BARS[i].constant, *name);
        assert_eq!(BARS[i].npcs, *ids);
        assert_eq!(bc::ordinal_of(name), Some(i));
    }
    assert_eq!(bc::for_id(736), Some(8));
    assert_eq!(bc::for_id(1), None);
    // Two lines of dialogue for the Blue Moon and the Rising Sun only.
    let two: Vec<usize> = (0..10).filter(|&i| BARS[i].dialogue.len() > 1).collect();
    assert_eq!(two, [0, 8]);
}

#[test]
fn the_manager_finishes_resets_and_draws() {
    let mut m = Manager::default();
    assert!(!m.is_finished());
    for i in 0..10 {
        m.complete(i);
    }
    assert!(m.is_finished());
    m.started = true;
    m.reset();
    assert_eq!(m, Manager::default());
    m.complete(0);
    let mut r = Rec::default();
    bc::read(&mut r, &m).unwrap();
    assert_eq!(r.calls[0], "open 220");
    assert_eq!(
        r.calls[1],
        "string 1 <col=0000FF>The Official Alfred Grimhand Barcrawl!"
    );
    assert_eq!(r.calls[2], "string 3 <col=00FF00>BlueMoon Inn - Complete!");
    assert_eq!(
        r.calls[11],
        "string 12 <col=FF0000>Rusty Anchor Inn - Not Completed..."
    );
    for i in 0..10 {
        m.complete(i);
    }
    let mut r = Rec::default();
    bc::read(&mut r, &m).unwrap();
    assert_eq!(
        r.calls,
        ["message You are too drunk to be able to read the barcrawl card."]
    );
}

#[test]
fn the_save_hooks_round_trip_and_fail_as_the_original() {
    let mut m = Manager {
        started: true,
        ..Manager::default()
    };
    m.complete(3);
    let mut root = Json::object();
    m.save(&mut root).unwrap();
    let crawl = root.get("barCrawl").unwrap();
    assert!(matches!(crawl.get("started"), Some(Json::Bool(true))));
    let mut back = Manager::default();
    back.parse(&root).unwrap();
    assert_eq!(back, m);
    // No barCrawl: nothing read.
    let mut fresh = Manager::default();
    fresh.parse(&Json::object()).unwrap();
    assert_eq!(fresh, Manager::default());
    // Eleven bars: the first ten written, then the index fails.
    let mut long = Json::object();
    let mut crawl = Json::object();
    crawl.put("started", Json::Bool(false)).unwrap();
    crawl
        .put("bars", Json::Array(vec![Json::Bool(true); 11]))
        .unwrap();
    long.put("barCrawl", crawl).unwrap();
    let mut m = Manager::default();
    assert_eq!(m.parse(&long), Err(SaveError::Index));
    assert!(m.is_finished());
}

#[test]
fn messages_and_effects_are_the_originals() {
    let run = |ordinal: usize, start: bool, effect: bool| {
        let mut r = Rec {
            hitpoints: 10,
            ..Rec::default()
        };
        if effect {
            bc::effect(&mut r, ordinal).unwrap();
        } else {
            bc::message(&mut r, ordinal, start).unwrap();
        }
        r.calls
    };
    assert_eq!(
        run(0, true, false),
        [
            "message You buy some Uncle Humphrey's Gutrot.",
            "message You drink the Uncle Humphrey's Gutrot."
        ]
    );
    assert_eq!(
        run(0, false, true),
        [
            "chat Blearrgh!",
            "hit 1",
            "update 0 -1 0",
            "update 1 -1 0",
            "update 2 -1 0",
            "update 13 -1 0"
        ]
    );
    // BLUEBERRY_BAR's start: the default "You buy a a ..." (isPlusN false).
    assert_eq!(
        run(1, true, false),
        [
            "message You buy a a Fire Toad Blast.",
            "message Your mouth and throat burns as you gulp it down."
        ]
    );
    // FLYING_HORSE_INN: 15% of the hitpoints level, truncated.
    assert_eq!(run(4, false, true), ["level 3", "hit 1"]);
    // FORESTERS_ARMS: addBonus(player, ATTACK, ...) lowers by 0.
    assert_eq!(
        run(5, false, true),
        [
            "update 1 0 0",
            "update 9 0 0",
            "update 11 0 0",
            "update 8 0 0"
        ]
    );
    assert_eq!(
        run(7, false, false),
        [
            "message Zamo signs your card.",
            "dialogue Mmmmm, dat was luverly..."
        ]
    );
    assert_eq!(run(8, true, false)[0], "shake");
    assert_eq!(
        run(9, false, false),
        ["message The bartender signs your card."]
    );
    assert_eq!(run(9, false, true), ["chat Hiccup!"]);
    assert!(bc::is_plus_n("Apple") && !bc::is_plus_n("Fire"));
    assert!(bc::is_plus_n("Hand of Death") && !bc::is_plus_n("Heart Stopper"));
}
