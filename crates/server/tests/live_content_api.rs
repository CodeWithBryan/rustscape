//! The live ContentAPI binding (world/live/ported/content_api.rs, `LiveApi`)
//! in-process over the booted world (`world::live::boot`, as
//! `rs09-server --world` boots it): the arms an in-process world can reach
//! without a logged-in player (items and their definitions, the shops by NPC,
//! an NPC's ForceChat and animations, the configuration and diary reads) and
//! the named refusals of what the binding does not bind. The player arms
//! (containers, attributes and their events, interfaces, messages, skills,
//! drops, openNpcShop) run in live_world's `everyday` scenario.
//!
//! Needs the pinned cache (`assets/cache`) and the world data
//! (`runs/startup-loaders-oracle/template`, or `RS09_STARTUP_WORLD`);
//! without them the test prints SKIPPED and checks nothing.
use rs09_server::world::{
    content::REFUSED,
    content_api::{self as api, Host as _, Member, Value},
    dialogue::Error,
    live::{
        P,
        boot::{self, Options},
        host::Live,
        ported::content_api::Node,
    },
    player_managers::diary_data::TYPES,
};
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn inputs() -> Option<(PathBuf, PathBuf)> {
    let cache = std::env::var_os("RS09_CACHE")
        .map(PathBuf::from)
        .unwrap_or_else(|| root().join("assets/cache"));
    let data = std::env::var_os("RS09_STARTUP_WORLD")
        .map(PathBuf::from)
        .unwrap_or_else(|| root().join("runs/startup-loaders-oracle/template"));
    (cache.join("main_file_cache.dat2").exists()
        && data.join("worldprops/default.conf").exists()
        && data.join("data/configs/npc_spawns.json").exists())
    .then_some((cache, data))
}

fn booted() -> Option<Live> {
    let Some((cache, data)) = inputs() else {
        eprintln!("SKIPPED: needs assets/cache and the start-up world data");
        return None;
    };
    let saves = std::env::temp_dir().join(format!("rs09-live-content-api-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&saves);
    let (sender, _receiver) = std::sync::mpsc::channel();
    let booted = boot::boot(
        &Options {
            data,
            cache,
            saves,
            verbose: false,
            event_probe: Vec::new(),
            content_probe: None,
            quest_probe: false,
            skip_tutorial_login: true,
        },
        sender,
    )
    .expect("the live world boots");
    Some(booted.live)
}

/// Any start-up NPC of the world.
fn some_npc(live: &mut Live) -> P {
    let mut nodes: Vec<usize> = live.inner.npcs.rows.keys().copied().collect();
    nodes.sort_unstable();
    live.combat_entity(nodes[0]).expect("an NPC handle")
}

fn refused<T: std::fmt::Debug>(r: Result<T, Error>) -> String {
    match r {
        Err(Error::Binding(m)) if m.contains(REFUSED) => m,
        other => panic!("not a named refusal: {other:?}"),
    }
}

#[test]
fn the_live_binding_answers_and_refuses_by_name() {
    let Some(mut live) = booted() else {
        return;
    };
    let npc = some_npc(&mut live);

    // Item(id, amount, charge) and the definitions ContentAPI reads.
    let (amount, coins, dagger) = live
        .with_content_api(|h| {
            let item = api::new_item(h, 995, 5, 1000)?;
            Ok((
                h.item_amount(&item),
                h.item_definition(995).unwrap().stackable,
                h.item_definition(1205).unwrap().equip_slot,
            ))
        })
        .unwrap();
    assert_eq!(amount, 5);
    assert!(coins, "coins are stackable");
    assert_eq!(dagger, Some(Value::Int(3)), "a dagger's equipment slot");

    // Shops.shopsByNpc: the Lumbridge general store's keeper has one.
    let (keeper, none) = live
        .with_content_api(|h| Ok((h.shop_by_npc(520).is_some(), h.shop_by_npc(-5).is_some())))
        .unwrap();
    assert!(keeper && !none);

    // ServerConstants.MAX_PATHFIND_DISTANCE and DiaryType.levelNames are the
    // world's own values.
    let (distance, names) = live
        .with_content_api(|h| Ok((h.max_pathfind_distance(), h.diary_level_names("LUMBRIDGE"))))
        .unwrap();
    assert!(distance > 0, "the configured pathfinding distance");
    let lumbridge = TYPES.iter().find(|t| t.constant == "LUMBRIDGE").unwrap();
    assert_eq!(names, lumbridge.level_names);

    // An NPC's ForceChat and animations, through the update masks and its
    // Animator.
    let node = Node::Npc(npc.clone());
    live.with_content_api(|h| api::ui::send_chat(h, &node, "Hello.", -1))
        .unwrap();
    assert!(live.npc_masks_required(npc.node()), "the ForceChat mask");
    live.with_content_api(|h| api::visuals::animate(h, &node, &Value::Int(863), false))
        .unwrap();
    live.with_content_api(|h| api::visuals::animate(h, &node, &Value::Int(863), true))
        .unwrap();
    live.with_content_api(|h| api::visuals::visualize(h, &node, &Value::Int(863), &Value::Int(86)))
        .unwrap();

    // Named refusals: a delayed sendChat (a queued script) and a member the
    // binding does not bind. A player-only member on an NPC is a
    // ClassCastException.
    let delayed = refused(live.with_content_api(|h| api::ui::send_chat(h, &node, "Later.", 2)));
    assert!(delayed.contains("queued scripts"), "{delayed}");
    let member = refused(live.with_content_api(|h| {
        h.call(Member::LockInteractions, vec![api::Arg::Node(node.clone())])
            .map(|_| ())
    }));
    assert!(member.contains("ActionLocks.lockInteractions"), "{member}");
    let attribute = live
        .with_content_api(|h| api::state::get_attribute(h, &node, "key", Value::Null).map(|_| ()));
    assert_eq!(attribute, Err(Error::Cast));
}
