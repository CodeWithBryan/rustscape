//! Replays the construction corpus (oracle/construction) over the native
//! library: the tables through their native accessors, the house cases over
//! a `Manager` with a recording host answering from the case.
use rs09_server::world::construction::{
    self as c, Error, Host, Manager, house, tables, types::HotspotType,
};
use serde_json::{Value, json};

struct Recorder<'a> {
    case: &'a Value,
    trace: Vec<Value>,
}
impl Host for Recorder<'_> {
    fn region_load(&mut self, region: i32) -> c::Result<()> {
        self.trace.push(json!(["regionLoad", region, true]));
        Ok(())
    }
    fn log(&mut self, origin: &str, level: &str, message: &str) {
        self.trace.push(json!(["log", origin, level, message]));
    }
    fn static_level(&mut self, skill: i32) -> c::Result<i32> {
        let level = self.case["levels"][skill.to_string()]
            .as_i64()
            .map_or(if skill == 3 { 10 } else { 1 }, |v| v as i32);
        self.trace.push(json!(["staticLevel", skill, level]));
        Ok(level)
    }
}

fn error(e: Error) -> Value {
    json!(match e {
        Error::Null => "Null",
        Error::Index => "Index",
        Error::Cast => "Cast",
        Error::NumberFormat => "NumberFormat",
        Error::IllegalArgument => "IllegalArgument",
        Error::Service(s) => panic!("service failure {s}"),
    })
}

fn named<T>(table: &[T], name: &str, f: impl Fn(&T) -> &str) -> usize {
    table.iter().position(|t| f(t) == name).unwrap()
}

fn house_json(m: &Manager) -> Value {
    let mut rooms = Vec::new();
    for (z, plane) in m.rooms.iter().enumerate() {
        for (x, column) in plane.iter().enumerate() {
            for (y, room) in column.iter().enumerate() {
                let Some(r) = room else { continue };
                rooms.push(json!({
                    "at": [z, x, y],
                    "properties": r.properties().name,
                    "rotation": c::direction_name(r.rotation),
                    "chunk": [r.chunk.region, r.chunk.x, r.chunk.y, r.chunk.plane],
                    "hotspots": r.hotspots.iter().map(|h| h.decoration_index).collect::<Vec<_>>(),
                }));
            }
        }
    }
    let mut out = json!({
        "location": tables::HOUSE_LOCATIONS[m.location].name,
        "style": tables::HOUSING_STYLES[m.style].name,
        "crest": tables::CRESTS[m.crest].name,
        "hasDungeon": m.has_dungeon,
        "buildingMode": m.building_mode,
        "locked": m.locked,
        "rooms": rooms,
    });
    if let Some(s) = &m.servant {
        let mut so =
            json!({"type": tables::SERVANTS[s.kind].name, "uses": s.uses, "greet": s.greet});
        if let Some((id, amount)) = s.item {
            so["item"] = json!([id, amount]);
        }
        out["servant"] = so;
    }
    out
}

fn step(m: &mut Manager, host: &mut Recorder, op: &Value) -> c::Result<Value> {
    let s = |k: &str| op[k].as_str().unwrap();
    let n = |k: &str| op[k].as_i64().unwrap() as i32;
    let location = |name: &str| named(tables::HOUSE_LOCATIONS, name, |l| l.name);
    let style = |name: &str| named(tables::HOUSING_STYLES, name, |l| l.name);
    Ok(match s("op") {
        "parse" => {
            let data = rs09_game_core::java_json::parse(s("data")).unwrap();
            m.parse(host, &data)?;
            Value::Null
        }
        "createNewHouseAt" => {
            m.create_new_house_at(host, location(s("location")))?;
            Value::Null
        }
        "redecorate" => {
            m.redecorate(host, style(s("style")))?;
            Value::Null
        }
        "setLocation" => {
            m.location = location(s("location"));
            Value::Null
        }
        "setStyle" => {
            m.style = style(s("style"));
            Value::Null
        }
        "setCrest" => {
            m.crest = named(tables::CRESTS, s("crest"), |c| c.name);
            Value::Null
        }
        "hasHouse" => json!(m.has_house()),
        "hasDungeon" => json!(m.has_dungeon),
        "roomAmount" => json!(m.room_amount()),
        "portalAmount" => json!(m.portal_amount()),
        "hasRoomAt" => json!(m.has_room_at(n("z"), n("x"), n("y"))?),
        "maxDimension" => json!(Manager::maximum_dimension(host)?),
        "maxRooms" => json!(Manager::maximum_rooms(host)?),
        "hasServant" => json!(m.servant.is_some()),
        "isLoaded" => json!(false),
        "enterLocation" => {
            json!(Manager::enter_location_unbuilt(host).map(|(x, y, z)| json!([x, y, z])))
        }
        "boundaries" => {
            let (x, y, w, h) = m.boundaries();
            json!([x, y, w, h])
        }
        "locationLevel" => json!(house::location_has_level(host, location(s("location")))?),
        "styleLevel" => json!(house::style_has_level(host, style(s("style")))?),
        "createRoom" => {
            let props = named(tables::ROOMS, s("room"), |r| r.name);
            let room = m.create_room(host, props)?;
            m.rooms[n("z") as usize][n("x") as usize][n("y") as usize] = Some(room);
            Value::Null
        }
        other => panic!("unknown op {other}"),
    })
}

fn tables_json() -> Value {
    let deco_name = |i: &Option<usize>| i.map(|i| tables::DECORATIONS[i].name);
    let items = |v: &[(i32, i32)]| v.iter().map(|(i, a)| json!([i, a])).collect::<Vec<_>>();
    json!({
        "houseLocations": tables::HOUSE_LOCATIONS.iter().map(|l| json!({
            "name": l.name, "displayName": l.display_name, "portalId": l.portal_id,
            "exit": l.exit.map(|(x, y, z)| json!([x, y, z])), "cost": l.cost, "level": l.level,
        })).collect::<Vec<_>>(),
        "housingStyles": tables::HOUSING_STYLES.iter().map(|s| json!({
            "name": s.name, "level": s.level, "cost": s.cost, "regionId": s.region_id, "plane": s.plane,
            "doorId": s.door_id, "secondDoorId": s.second_door_id, "wallId": s.wall_id,
            "secondWallId": s.second_wall_id, "window": tables::DECORATIONS[s.window].name,
        })).collect::<Vec<_>>(),
        "dungeonWalls": (12990..13100).filter(|id| c::is_dungeon_wall(*id)).collect::<Vec<_>>(),
        "crests": tables::CRESTS.iter().map(|c| json!({"name": c.name, "crestName": c.crest_name, "cost": c.cost})).collect::<Vec<_>>(),
        "rooms": tables::ROOMS.iter().map(|r| json!({
            "name": r.name, "displayName": r.display_name, "cost": r.cost, "level": r.level, "z": r.z,
            "chunkX": r.chunk_x, "chunkY": r.chunk_y, "land": r.land, "roof": r.roof, "dungeon": r.dungeon,
            "chamber": r.chamber,
            "hotspots": r.hotspots.iter().map(|&(h, a, b, x2, y2)| json!([tables::HOTSPOTS[h].name, a, b, x2, y2])).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "hotspots": tables::HOTSPOTS.iter().map(|h| json!({
            "name": h.name, "objectId": h.object_id, "objectIds": h.object_ids,
            "type": match h.kind {
                HotspotType::Individual => "INDIVIDUAL", HotspotType::Recursive => "RECURSIVE",
                HotspotType::Linked => "LINKED", HotspotType::Crest => "CREST", HotspotType::Staircase => "STAIRCASE",
            },
            "animation": h.animation,
            "decorations": h.decorations.iter().map(deco_name).collect::<Vec<_>>(),
            "linked": h.linked.map(|g| tables::LINKED[g].iter().map(|i| tables::HOTSPOTS[*i].name).collect::<Vec<_>>()),
        })).collect::<Vec<_>>(),
        "decorations": tables::DECORATIONS.iter().map(|d| json!({
            "name": d.name, "objectId": d.object_id, "objectIds": d.object_ids,
            "interfaceItem": d.interface_item, "level": d.level, "experience": d.experience,
            "tools": d.tools, "items": items(d.items), "refundItems": items(d.refund_items),
            "flatpackItemId": d.flatpack_item_id, "invisible": d.invisible,
            "reqsText": c::reqs_text(d, |id| format!("item{id}")),
            "nailAmount": c::nail_amount(d),
        })).collect::<Vec<_>>(),
        "nails": tables::NAILS.iter().map(|n| json!({"name": n.name, "itemId": n.item_id, "bendRate": n.bend_rate})).collect::<Vec<_>>(),
        "servants": tables::SERVANTS.iter().map(|s| json!({
            "name": s.name, "npcId": s.npc_id, "cost": s.cost, "capacity": s.capacity,
            "level": s.level, "timer": s.timer, "food": items(s.food),
        })).collect::<Vec<_>>(),
    })
}

/// One case's expected value, natively.
pub fn replay(case: &Value) -> Value {
    if case.get("tables").is_some() {
        return json!([tables_json()]);
    }
    let mut m = Manager::default();
    let mut out = Vec::new();
    for op in case["actions"].as_array().unwrap() {
        let mut host = Recorder {
            case,
            trace: Vec::new(),
        };
        let mut result = serde_json::Map::new();
        match step(&mut m, &mut host, op) {
            Ok(value) => {
                result.insert("result".into(), value);
            }
            Err(e) => {
                result.insert("throws".into(), error(e));
            }
        }
        result.insert("trace".into(), Value::Array(host.trace));
        result.insert("house".into(), house_json(&m));
        out.push(Value::Object(result));
    }
    Value::Array(out)
}
