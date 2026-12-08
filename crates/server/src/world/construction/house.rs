//! HouseManager's data: the location, style, crest, servant and the
//! 4 x 8 x 8 rooms, parsed from and saved to the character file, and the
//! queries the estate agent and the house use. Region building, decoration
//! loading, the zone and the servant's NPC are later parts of the port.
use super::{Error, Host, Result, parse_int, style, tables, types::RoomProperties};
use crate::player::save::{House, Room as SavedRoom, Servant as SavedServant};
use rs09_game_core::java_json::Json;

/// HouseLocation.NOWHERE, RIMMINGTON.
pub const NOWHERE: usize = 0;
pub const RIMMINGTON: usize = 1;
/// HousingStyle.BASIC_WOOD.
pub const BASIC_WOOD: usize = 0;
/// CrestType.ASGARNIA (a save without a crest), NULL.
pub const ASGARNIA: usize = 1;
pub const NULL_CREST: usize = 16;
/// RoomProperties.GARDEN, FORMAL_GARDEN.
pub const GARDEN: usize = 1;
pub const FORMAL_GARDEN: usize = 14;
/// Room.CHUNK identity: the template chunk a room is copied from
/// (`region.getChunks()[chunkX][chunkY][plane]` of the style's region).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chunk {
    pub region: i32,
    pub x: i32,
    pub y: i32,
    pub plane: i32,
}

/// `Hotspot`: a copy of the room properties' hotspot with its built
/// decoration (-1: none) and current position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hotspot {
    /// An index of `tables::HOTSPOTS`.
    pub hotspot: usize,
    pub chunk_x: i32,
    pub chunk_y: i32,
    pub chunk_x2: i32,
    pub chunk_y2: i32,
    pub current_x: i32,
    pub current_y: i32,
    pub decoration_index: i32,
}

/// `Room`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Room {
    /// An index of `tables::ROOMS`.
    pub properties: usize,
    /// A Direction value (NORTH 0).
    pub rotation: i32,
    pub hotspots: Vec<Hotspot>,
    pub chunk: Chunk,
}
impl Room {
    pub fn properties(&self) -> &'static RoomProperties {
        &tables::ROOMS[self.properties]
    }
    /// `new Room(properties)` then `configure(style)`: the properties'
    /// hotspots copied and the room decorated.
    pub fn configure(host: &mut impl Host, properties: usize, style: usize) -> Result<Self> {
        let hotspots = tables::ROOMS[properties]
            .hotspots
            .iter()
            .map(|&(hotspot, chunk_x, chunk_y, chunk_x2, chunk_y2)| Hotspot {
                hotspot,
                chunk_x,
                chunk_y,
                chunk_x2,
                chunk_y2,
                current_x: chunk_x,
                current_y: chunk_y,
                decoration_index: -1,
            })
            .collect();
        let mut room = Room {
            properties,
            rotation: 0,
            hotspots,
            chunk: Chunk {
                region: 0,
                x: 0,
                y: 0,
                plane: 0,
            },
        };
        room.decorate(host, style)?;
        Ok(room)
    }
    /// `decorate(style)`: the style's template region loaded and the
    /// room's template chunk taken from it.
    pub fn decorate(&mut self, host: &mut impl Host, style: usize) -> Result<()> {
        let s = &tables::HOUSING_STYLES[style];
        host.region_load(s.region_id)?;
        let p = self.properties();
        self.chunk = Chunk {
            region: s.region_id,
            x: p.chunk_x,
            y: p.chunk_y,
            plane: s.plane,
        };
        Ok(())
    }
}

/// HouseManager.Servant's saved fields (the NPC itself is not spawned here).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Servant {
    /// An index of `tables::SERVANTS`.
    pub kind: usize,
    pub uses: i32,
    pub item: Option<(i32, i32)>,
    pub greet: bool,
}

/// `HouseManager`'s data. Rooms are `[plane][x][y]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Manager {
    pub location: usize,
    pub style: usize,
    pub crest: usize,
    pub servant: Option<Servant>,
    pub rooms: Vec<Vec<Vec<Option<Room>>>>,
    pub building_mode: bool,
    pub locked: bool,
    pub has_dungeon: bool,
}
impl Default for Manager {
    /// A new HouseManager: no house, basic wood, no crest, no rooms.
    fn default() -> Self {
        Self {
            location: NOWHERE,
            style: BASIC_WOOD,
            crest: NULL_CREST,
            servant: None,
            rooms: empty_rooms(),
            building_mode: false,
            locked: false,
            has_dungeon: false,
        }
    }
}

fn empty_rooms() -> Vec<Vec<Vec<Option<Room>>>> {
    vec![vec![vec![None; 8]; 8]; 4]
}

/// `data.get(key).toString()`: a missing key is a NullPointerException.
fn text(data: &Json, key: &str) -> Result<String> {
    match data.get(key) {
        None | Some(Json::Null) => Err(Error::Null),
        Some(value) => Ok(value.text()),
    }
}

fn int(data: &Json, key: &str) -> Result<i32> {
    parse_int(&text(data, key)?)
}

/// `values()[i]` of a table of `len` entries.
fn ordinal(i: i32, len: usize) -> Result<usize> {
    usize::try_from(i)
        .ok()
        .filter(|&i| i < len)
        .ok_or(Error::Index)
}

/// `(JSONObject) value`: null passes the cast.
fn as_object(value: Option<&Json>) -> Result<Option<&Json>> {
    match value {
        None | Some(Json::Null) => Ok(None),
        Some(value @ Json::Object(_)) => Ok(Some(value)),
        Some(_) => Err(Error::Cast),
    }
}

/// `(JSONArray) value`.
fn as_array(value: Option<&Json>) -> Result<Option<&[Json]>> {
    match value {
        None | Some(Json::Null) => Ok(None),
        Some(Json::Array(values)) => Ok(Some(values)),
        Some(_) => Err(Error::Cast),
    }
}

impl Manager {
    /// `parse(data)`, in the original's order: what it set before a
    /// failure stays set.
    pub fn parse(&mut self, host: &mut impl Host, data: &Json) -> Result<()> {
        self.location = ordinal(int(data, "location")?, tables::HOUSE_LOCATIONS.len())?;
        self.style = ordinal(int(data, "style")?, tables::HOUSING_STYLES.len())?;
        self.crest = match data.get("crest") {
            None | Some(Json::Null) => ASGARNIA,
            Some(raw) => ordinal(parse_int(&raw.text())?, tables::CRESTS.len())?,
        };
        if let Some(raw) = data.get("servant").filter(|v| !matches!(v, Json::Null)) {
            let Json::Object(_) = raw else {
                return Err(Error::Cast);
            };
            self.servant = Some(parse_servant(raw)?);
        }
        let rooms = as_array(data.get("rooms"))?.ok_or(Error::Null)?;
        for rm in rooms {
            let rm = as_object(Some(rm))?.ok_or(Error::Null)?;
            let z = int(rm, "z")?;
            let x = int(rm, "x")?;
            let y = int(rm, "y")?;
            if z == 3 {
                self.has_dungeon = true;
            }
            // `rooms[z][x][y] = new Room(...)`: the plane and column are read
            // first, the right-hand side is evaluated, then y is checked.
            let zi = ordinal(z, 4)?;
            let xi = ordinal(x, 8)?;
            let properties = ordinal(int(rm, "properties")?, tables::ROOMS.len())?;
            let yi = ordinal(y, 8)?;
            let _ = (zi, xi);
            let room = Room::configure(host, properties, self.style)?;
            self.rooms[zi][xi][yi] = Some(room);
            let rotation = super::direction(int(rm, "rotation")?)?;
            self.rooms[zi][xi][yi].as_mut().unwrap().rotation = rotation;
            let hotspots = as_array(rm.get("hotspots"))?.ok_or(Error::Null)?;
            for spot in hotspots {
                let spot = as_object(Some(spot))?.ok_or(Error::Null)?;
                let index = int(spot, "hotspotIndex")?;
                let room = self.rooms[zi][xi][yi].as_mut().unwrap();
                let index = ordinal(index, room.hotspots.len())?;
                let decoration = int(spot, "decorationIndex")?;
                room.hotspots[index].decoration_index = decoration;
            }
        }
        Ok(())
    }

    /// `createNewHouseAt(location)`: every room cleared, the garden with its
    /// portal at (4, 3), redecorated in basic wood, then the location.
    pub fn create_new_house_at(&mut self, host: &mut impl Host, location: usize) -> Result<()> {
        self.rooms = empty_rooms();
        let mut room = Room::configure(host, GARDEN, self.style)?;
        room.hotspots[0].decoration_index = 0;
        self.rooms[0][4][3] = Some(room);
        self.redecorate(host, BASIC_WOOD)?;
        self.location = location;
        Ok(())
    }

    /// `redecorate(style)`: the style set, every room decorated in it.
    pub fn redecorate(&mut self, host: &mut impl Host, style: usize) -> Result<()> {
        self.style = style;
        for plane in &mut self.rooms {
            for column in plane {
                for room in column.iter_mut().flatten() {
                    room.decorate(host, style)?;
                }
            }
        }
        Ok(())
    }

    /// `Room.create(player, properties)`: a room configured in this style.
    pub fn create_room(&self, host: &mut impl Host, properties: usize) -> Result<Room> {
        Room::configure(host, properties, self.style)
    }

    pub fn has_house(&self) -> bool {
        self.location != NOWHERE
    }

    /// `getRoomAmount()`: every room that is not a roof.
    pub fn room_amount(&self) -> i32 {
        self.rooms
            .iter()
            .flatten()
            .flatten()
            .flatten()
            .filter(|r| !r.properties().roof)
            .count() as i32
    }

    /// `getPortalAmount()`: gardens on the ground plane whose first hotspot
    /// (the centrepiece) holds the portal.
    pub fn portal_amount(&self) -> i32 {
        self.rooms[0]
            .iter()
            .flatten()
            .flatten()
            .filter(|r| {
                (r.properties == GARDEN || r.properties == FORMAL_GARDEN)
                    && r.hotspots[0].decoration_index == 0
            })
            .count() as i32
    }

    /// `hasRoomAt(z, roomX, roomY)`.
    pub fn has_room_at(&self, z: i32, x: i32, y: i32) -> Result<bool> {
        let room = self
            .rooms
            .get(ordinal(z, 4)?)
            .and_then(|p| p.get(ordinal(x, 8).ok()?))
            .ok_or(Error::Index)?
            .get(ordinal(y, 8)?)
            .ok_or(Error::Index)?;
        Ok(room.as_ref().is_some_and(|r| !r.properties().roof))
    }

    /// `getBoundaries()`: the ground plane's rooms' rectangle (x, y, width, height).
    pub fn boundaries(&self) -> (i32, i32, i32, i32) {
        let (mut start_x, mut start_y, mut end_x, mut end_y) = (99, 99, 0, 0);
        for x in 0..8 {
            for y in 0..8 {
                if self.rooms[0][x][y].is_some() {
                    let (x, y) = (x as i32, y as i32);
                    start_x = start_x.min(x);
                    start_y = start_y.min(y);
                    end_x = end_x.max(x);
                    end_y = end_y.max(y);
                }
            }
        }
        (start_x, start_y, end_x - start_x + 1, end_y - start_y + 1)
    }

    /// `getMaximumDimension(player)`.
    pub fn maximum_dimension(host: &mut impl Host) -> Result<i32> {
        let level = host.static_level(super::CONSTRUCTION)?;
        Ok(match level {
            60.. => 7,
            45.. => 6,
            30.. => 5,
            15.. => 4,
            _ => 3,
        })
    }

    /// `getMaximumRooms(player)`.
    pub fn maximum_rooms(host: &mut impl Host) -> Result<i32> {
        let level = host.static_level(super::CONSTRUCTION)?;
        Ok(match level {
            99.. => 30,
            96.. => 29,
            92.. => 28,
            86.. => 27,
            80.. => 26,
            74.. => 25,
            68.. => 24,
            62.. => 23,
            56.. => 22,
            50.. => 21,
            _ => 20,
        })
    }

    /// `getEnterLocation()` while no house region is built: logged, null.
    pub fn enter_location_unbuilt(host: &mut impl Host) -> Option<(i32, i32, i32)> {
        host.log("HouseManager", "ERR", "House wasn't constructed yet!");
        None
    }

    /// The saved view PlayerSaver.saveHouseData writes.
    pub fn saved(&self) -> House {
        House {
            location: self.location as i32,
            style: self.style as i32,
            crest: self.crest as i32,
            servant: self.servant.as_ref().map(|s| SavedServant {
                kind: s.kind as i32,
                uses: s.uses,
                item: s.item,
                greet: s.greet,
            }),
            rooms: self
                .rooms
                .iter()
                .map(|plane| {
                    plane
                        .iter()
                        .map(|column| {
                            column
                                .iter()
                                .map(|room| {
                                    room.as_ref().map(|r| SavedRoom {
                                        properties: r.properties as i32,
                                        rotation: r.rotation,
                                        hotspots: r
                                            .hotspots
                                            .iter()
                                            .map(|h| h.decoration_index)
                                            .collect(),
                                    })
                                })
                                .collect()
                        })
                        .collect()
                })
                .collect(),
        }
    }
}

/// `HouseLocation.hasLevel(player)`.
pub fn location_has_level(host: &mut impl Host, location: usize) -> Result<bool> {
    Ok(host.static_level(super::CONSTRUCTION)? >= tables::HOUSE_LOCATIONS[location].level)
}

/// `HousingStyle.hasLevel(player)`.
pub fn style_has_level(host: &mut impl Host, ordinal: usize) -> Result<bool> {
    Ok(host.static_level(super::CONSTRUCTION)? >= style(ordinal as i32)?.level)
}

/// `Servant.parse(data)`.
fn parse_servant(data: &Json) -> Result<Servant> {
    let kind = ordinal(int(data, "type")?, tables::SERVANTS.len())?;
    let uses = int(data, "uses")?;
    let item = match as_object(data.get("item"))? {
        None => None,
        Some(item) => Some((int(item, "id")?, int(item, "amount")?)),
    };
    let greet = match data.get("greet") {
        None | Some(Json::Null) => return Err(Error::Null),
        Some(Json::Bool(b)) => *b,
        Some(_) => return Err(Error::Cast),
    };
    Ok(Servant {
        kind,
        uses,
        item,
        greet,
    })
}
